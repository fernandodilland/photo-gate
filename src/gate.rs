use crate::{Luma, Metrics};
use std::fmt;

/// The limits a photo has to meet.
///
/// The defaults are deliberately tolerant: they are meant to stop photos that
/// most people would call unusable, not to pick the best ones.
///
/// ```
/// use photo_gate::Gate;
///
/// // A strict gate for a print catalogue.
/// let gate = Gate::new().min_side(1600).max_blur(0.45);
/// # let _ = gate;
/// ```
#[derive(Debug, Clone, PartialEq)]
#[must_use = "a gate does nothing until it checks a photo"]
pub struct Gate {
    min_side: u32,
    max_blur: f32,
    min_highlights: u8,
    max_shadows: u8,
    min_contrast: u8,
    max_blockiness: f32,
}

impl Default for Gate {
    fn default() -> Self {
        Self {
            min_side: 480,
            max_blur: 0.6,
            min_highlights: 80,
            max_shadows: 175,
            min_contrast: 40,
            max_blockiness: 1.8,
        }
    }
}

impl Gate {
    /// The default limits.
    pub fn new() -> Self {
        Self::default()
    }

    /// Smallest acceptable value of the shortest side, in pixels. Default: 480.
    pub fn min_side(mut self, pixels: u32) -> Self {
        self.min_side = pixels;
        self
    }

    /// Largest acceptable [`Metrics::blur`]. Default: 0.6.
    pub fn max_blur(mut self, blur: f32) -> Self {
        self.max_blur = blur;
        self
    }

    /// Smallest acceptable [`Metrics::highlights`]. Default: 80.
    pub fn min_highlights(mut self, brightness: u8) -> Self {
        self.min_highlights = brightness;
        self
    }

    /// Largest acceptable [`Metrics::shadows`]. Default: 175.
    ///
    /// Raise it for white products on a white background.
    pub fn max_shadows(mut self, brightness: u8) -> Self {
        self.max_shadows = brightness;
        self
    }

    /// Smallest acceptable [`Metrics::contrast`]. Default: 40.
    pub fn min_contrast(mut self, contrast: u8) -> Self {
        self.min_contrast = contrast;
        self
    }

    /// Largest acceptable [`Metrics::blockiness`]. Default: 1.8.
    pub fn max_blockiness(mut self, blockiness: f32) -> Self {
        self.max_blockiness = blockiness;
        self
    }

    /// Measures a photo and compares it with the limits.
    #[must_use]
    pub fn check(&self, photo: &Luma<'_>) -> Report {
        self.judge(Metrics::measure(photo))
    }

    /// Compares measurements made earlier with the limits.
    ///
    /// Storing [`Metrics`] and judging them later lets you change the limits
    /// without reading every photo again.
    #[must_use]
    pub fn judge(&self, metrics: Metrics) -> Report {
        let checks = [
            (metrics.shortest_side < self.min_side, Issue::TooSmall),
            (metrics.blur > self.max_blur, Issue::Blurry),
            (
                metrics.highlights < self.min_highlights,
                Issue::Underexposed,
            ),
            (metrics.shadows > self.max_shadows, Issue::Overexposed),
            (metrics.contrast() < self.min_contrast, Issue::LowContrast),
            (metrics.blockiness > self.max_blockiness, Issue::Blocky),
        ];
        let issues = checks
            .into_iter()
            .filter_map(|(failed, issue)| failed.then_some(issue));
        Report {
            metrics,
            issues: issues.collect(),
        }
    }
}

/// A reason to ask for another photo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Issue {
    /// Too few pixels.
    TooSmall,
    /// Out of focus or shaken.
    Blurry,
    /// Too dark.
    Underexposed,
    /// Too bright.
    Overexposed,
    /// Hardly any difference between light and dark.
    LowContrast,
    /// Visible JPEG blocks.
    Blocky,
}

impl fmt::Display for Issue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::TooSmall => "the photo is too small",
            Self::Blurry => "the photo is blurry",
            Self::Underexposed => "the photo is too dark",
            Self::Overexposed => "the photo is too bright",
            Self::LowContrast => "the photo has too little contrast",
            Self::Blocky => "the photo is too compressed",
        })
    }
}

/// The outcome of checking one photo.
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    metrics: Metrics,
    issues: Vec<Issue>,
}

impl Report {
    /// Whether the photo met every limit.
    #[must_use]
    pub fn is_acceptable(&self) -> bool {
        self.issues.is_empty()
    }

    /// The limits the photo did not meet.
    #[must_use]
    pub fn issues(&self) -> &[Issue] {
        &self.issues
    }

    /// The numbers behind the verdict.
    #[must_use]
    pub fn metrics(&self) -> &Metrics {
        &self.metrics
    }
}
