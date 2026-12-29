use crate::{Gate, Luma, Metrics, Report};
use image::DynamicImage;

#[cfg_attr(docsrs, doc(cfg(feature = "image-025")))]
impl Gate {
    /// Checks an image from the `image` crate.
    ///
    /// Returns `None` if the image has no pixels. Transparency is ignored, so
    /// flatten images that have it onto their background first.
    #[must_use]
    pub fn check_image(&self, image: &DynamicImage) -> Option<Report> {
        Some(self.judge(Metrics::measure_image(image)?))
    }
}

#[cfg_attr(docsrs, doc(cfg(feature = "image-025")))]
impl Metrics {
    /// Measures an image from the `image` crate.
    ///
    /// Returns `None` if the image has no pixels.
    #[must_use]
    pub fn measure_image(image: &DynamicImage) -> Option<Self> {
        let luma = image.to_luma8();
        let (width, height) = luma.dimensions();
        Luma::new(luma.as_raw(), width, height).map(|luma| Self::measure(&luma))
    }
}
