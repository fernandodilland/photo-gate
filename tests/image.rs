//! Checks through the `image` crate, with real blurring and JPEG compression.
use image::{DynamicImage, GrayImage, Luma, codecs::jpeg::JpegEncoder};
use photo_gate::{Gate, Issue, Metrics};

/// A picture with edges in every direction and smooth areas in between.
fn picture() -> DynamicImage {
    let image = GrayImage::from_fn(640, 640, |x, y| {
        let (u, v) = (f64::from(x) / 640.0, f64::from(y) / 640.0);
        let shade = 60.0 + 90.0 * u + 40.0 * v;
        let disc = ((u * 7.0).fract() - 0.5).hypot((v * 7.0).fract() - 0.5) < 0.3;
        Luma([(shade + if disc { 60.0 } else { 0.0 }) as u8])
    });
    image.into()
}

fn issues(image: &DynamicImage) -> Vec<Issue> {
    Gate::new().check_image(image).unwrap().issues().to_vec()
}

#[test]
fn a_good_picture_passes() {
    assert_eq!(issues(&picture()), []);
}

#[test]
fn blur_grows_with_the_radius() {
    let blur = |sigma: f32| Metrics::measure_image(&picture().blur(sigma)).unwrap().blur;
    let sharp = Metrics::measure_image(&picture()).unwrap().blur;
    assert!(sharp < blur(1.0) && blur(1.0) < blur(2.0) && blur(2.0) < blur(4.0));
    assert_eq!(issues(&picture().blur(5.0)), [Issue::Blurry]);
}

#[test]
fn heavy_compression_leaves_visible_blocks() {
    let compressed = |quality| {
        let mut jpeg = Vec::new();
        JpegEncoder::new_with_quality(&mut jpeg, quality)
            .encode_image(&picture())
            .unwrap();
        Metrics::measure_image(&image::load_from_memory(&jpeg).unwrap())
            .unwrap()
            .blockiness
    };
    assert!(compressed(5) > 1.8);
    assert!(compressed(90) < 1.2);
}

#[test]
fn an_image_without_pixels_has_no_report() {
    assert!(
        Gate::new()
            .check_image(&DynamicImage::new_luma8(0, 0))
            .is_none()
    );
}
