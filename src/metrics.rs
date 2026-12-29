use crate::Luma;

/// Blur is measured on a copy whose longest side is at most this long.
const BLUR_SIDE: usize = 1024;
/// Radius of the extra blur: a 9-pixel average, as in the original paper.
const RADIUS: usize = 4;

/// The measurements behind a [`Report`](crate::Report).
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Metrics {
    /// The shortest side in pixels.
    pub shortest_side: u32,
    /// From 0 (sharp) to 1 (blurred).
    ///
    /// This is the metric of Crété et al., [*The blur effect*][paper] (2007):
    /// blur the image again and see how much local variation is lost. A sharp
    /// image loses a lot and a blurred one hardly changes. It is measured in
    /// both directions and the worst one counts, which also catches motion
    /// blur. Images over 1024 pixels are reduced first.
    ///
    /// A direction without any variation is left out. If neither has any, the
    /// result is 1.
    ///
    /// [paper]: https://hal.science/hal-00232709
    pub blur: f32,
    /// Mean brightness, from 0 to 255.
    pub brightness: f32,
    /// The brightness that 1% of the pixels do not reach.
    pub shadows: u8,
    /// The brightness that 1% of the pixels exceed.
    pub highlights: u8,
    /// How much stronger the steps between 8x8 blocks are than the steps inside
    /// them. Around 1 for an image without visible blocks.
    ///
    /// Only meaningful for an image that has not been resized or cropped since
    /// it was compressed, because that moves the grid.
    pub blockiness: f32,
}

impl Metrics {
    /// Measures an image.
    #[must_use]
    pub fn measure(image: &Luma<'_>) -> Self {
        let mut histogram = [0_u64; 256];
        image
            .pixels()
            .iter()
            .for_each(|p| histogram[usize::from(*p)] += 1);
        let total = image.pixels().len() as u64;
        let sum: u64 = histogram
            .iter()
            .zip(0_u64..)
            .map(|(count, value)| count * value)
            .sum();

        let small = image.reduced(BLUR_SIDE);
        let turned = image.transposed();
        Self {
            shortest_side: image.width().min(image.height()),
            blur: worst(
                directional_blur(&small),
                directional_blur(&small.transposed()),
            ),
            brightness: (sum as f64 / total as f64) as f32,
            shadows: percentile(&histogram, total / 100),
            highlights: percentile(&histogram, total - 1 - total / 100),
            blockiness: blockiness(image, &turned),
        }
    }

    /// The distance between [`shadows`](Self::shadows) and
    /// [`highlights`](Self::highlights).
    #[must_use]
    pub fn contrast(&self) -> u8 {
        self.highlights - self.shadows
    }
}

/// The brightness of the pixel at `position` if all pixels were sorted.
fn percentile(histogram: &[u64; 256], position: u64) -> u8 {
    let mut seen = 0;
    let found = histogram.iter().position(|count| {
        seen += count;
        seen > position
    });
    found.unwrap_or(255) as u8
}

/// Combines both directions. One without variation, as across stripes, says
/// nothing about blur.
fn worst(a: Option<f32>, b: Option<f32>) -> f32 {
    match (a, b) {
        (Some(a), Some(b)) => a.max(b),
        (a, b) => a.or(b).unwrap_or(1.0),
    }
}

/// The blur effect along rows, or `None` if they do not vary.
fn directional_blur(image: &Luma<'_>) -> Option<f32> {
    let (mut before, mut lost) = (0_f64, 0_f64);
    let mut smooth = Vec::new();
    for row in image.rows() {
        moving_average(row, &mut smooth);
        for (pair, smooth) in row.windows(2).zip(smooth.windows(2)) {
            let sharp = f64::from(pair[0].abs_diff(pair[1]));
            before += sharp;
            lost += (sharp - f64::from((smooth[0] - smooth[1]).abs())).max(0.0);
        }
    }
    (before > 0.0).then_some(((before - lost) / before) as f32)
}

/// A moving average that repeats the outermost pixels beyond the edge.
fn moving_average(row: &[u8], out: &mut Vec<f32>) {
    let last = row.len() - 1;
    let at = |i: usize| u32::from(row[i.saturating_sub(RADIUS).min(last)]);
    // `at(i)` is the pixel at `i - RADIUS`, clamped to the row.
    let mut sum: u32 = (0..=2 * RADIUS).map(at).sum();
    out.clear();
    for i in 0..row.len() {
        out.push(sum as f32 / (2 * RADIUS + 1) as f32);
        sum = sum + at(i + 2 * RADIUS + 1) - at(i);
    }
}

/// Compares steps across block boundaries with steps elsewhere, in the
/// direction where the grid shows the most.
fn blockiness(image: &Luma<'_>, turned: &Luma<'_>) -> f32 {
    let ratio = |image: &Luma<'_>| {
        // Sum and count of the steps, by column modulo 8.
        let mut steps = [(0_u64, 0_u64); 8];
        for row in image.rows() {
            for (x, pair) in row.windows(2).enumerate() {
                let (sum, count) = &mut steps[x % 8];
                *sum += u64::from(pair[0].abs_diff(pair[1]));
                *count += 1;
            }
        }
        let mean = |steps: &[(u64, u64)]| {
            let (sum, count) = steps.iter().fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
            sum as f64 / count.max(1) as f64
        };
        // The constant keeps nearly flat images from producing huge ratios.
        (mean(&steps[7..]) + 0.1) / (mean(&steps[..7]) + 0.1)
    };
    ratio(image).max(ratio(turned)) as f32
}
