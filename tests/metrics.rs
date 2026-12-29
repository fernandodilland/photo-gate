//! Measurements on raw buffers, which work without any feature.
use photo_gate::{Gate, Issue, Luma, Metrics};
use proptest::prelude::*;

fn check(value: impl Fn(u32, u32) -> u8, width: u32, height: u32) -> (Metrics, Vec<Issue>) {
    let data: Vec<u8> = (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .map(|(x, y)| value(x, y))
        .collect();
    let report = Gate::new().check(&Luma::new(&data, width, height).unwrap());
    (*report.metrics(), report.issues().to_vec())
}

#[test]
fn a_flat_image_has_no_detail_or_contrast() {
    let (metrics, issues) = check(|_, _| 128, 600, 600);
    assert!((metrics.blur - 1.0).abs() < f32::EPSILON);
    assert!((metrics.brightness - 128.0).abs() < f32::EPSILON);
    assert!((metrics.blockiness - 1.0).abs() < 1e-6);
    assert_eq!(issues, [Issue::Blurry, Issue::LowContrast]);
}

#[test]
fn exposure_uses_the_extremes_and_not_the_mean() {
    // A small bright subject on black is dark on average but well exposed.
    let night = |x: u32, y: u32| if x < 100 && y < 100 { 230 } else { 5 };
    assert_eq!(check(night, 600, 600).1, []);
    assert_eq!(
        check(|x, _| (x % 61) as u8, 600, 600).1,
        [Issue::Underexposed]
    );
    assert_eq!(
        check(|x, _| 206 + (x % 49) as u8, 600, 600).1,
        [Issue::Overexposed]
    );
}

#[test]
fn blur_in_a_single_direction_counts() {
    // Sharp from top to bottom, a slow ramp from left to right.
    let shaken =
        |x: u32, y: u32| (x % 200).min(200 - x % 200) as u8 + if y % 16 < 8 { 100 } else { 0 };
    assert!(check(shaken, 600, 600).0.blur > 0.8);
}

#[test]
fn stripes_are_not_blurry() {
    assert!(
        check(|x, _| if x % 14 < 7 { 40 } else { 200 }, 600, 600)
            .0
            .blur
            < 0.3
    );
    assert!(
        check(|_, y| if y % 14 < 7 { 40 } else { 200 }, 600, 600)
            .0
            .blur
            < 0.3
    );
}

#[test]
fn only_an_aligned_grid_is_a_block_pattern() {
    let checker = |shift: u32| {
        move |x: u32, y: u32| {
            if ((x + shift) / 8 + (y + shift) / 8).is_multiple_of(2) {
                100
            } else {
                120
            }
        }
    };
    assert!(check(checker(0), 512, 512).0.blockiness > 10.0);
    assert!(check(checker(3), 512, 512).0.blockiness < 1.0);
}

#[test]
fn small_photos_are_reported() {
    let (metrics, issues) = check(|x, _| if x % 14 < 7 { 0 } else { 255 }, 100, 900);
    assert_eq!(metrics.shortest_side, 100);
    assert_eq!(issues, [Issue::TooSmall]);
}

#[test]
fn limits_can_be_changed_after_measuring() {
    let (metrics, _) = check(|_, _| 128, 600, 600);
    assert!(
        Gate::new()
            .max_blur(1.0)
            .min_contrast(0)
            .judge(metrics)
            .is_acceptable()
    );
}

proptest! {
    #[test]
    fn any_size_and_content_stays_in_range(
        (width, height, data) in (1_u32..70, 1_u32..70).prop_flat_map(|(w, h)| {
            (Just(w), Just(h), proptest::collection::vec(any::<u8>(), (w * h) as usize))
        })
    ) {
        let m = Metrics::measure(&Luma::new(&data, width, height).unwrap());
        prop_assert!((0.0..=1.0).contains(&m.blur));
        prop_assert!((0.0..=255.0).contains(&m.brightness));
        prop_assert!(m.shadows <= m.highlights);
        prop_assert!(m.blockiness.is_finite() && m.blockiness > 0.0);
    }
}

#[test]
fn extreme_shapes_are_measured() {
    for (width, height) in [(5000, 1), (1, 5000), (5000, 3)] {
        let m = check(|x, y| ((x + y) % 7 * 30) as u8, width, height).0;
        assert_eq!(m.shortest_side, width.min(height));
    }
}
