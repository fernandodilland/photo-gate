//! Decide whether a photo is good enough to use, before anyone looks at it.
//!
//! People upload photos that are blurry, dark, washed out, tiny or compressed
//! many times over. This crate measures those defects and compares them with
//! limits you control, so an upload form can ask for a better photo at once.
//!
//! ```
//! use photo_gate::{Gate, Issue, Luma};
//!
//! // A flat, dark 800x600 image.
//! let pixels = vec![20_u8; 800 * 600];
//! let photo = Luma::new(&pixels, 800, 600).expect("the size matches the buffer");
//!
//! let report = Gate::new().check(&photo);
//! assert!(!report.is_acceptable());
//! assert!(report.issues().contains(&Issue::Underexposed));
//! ```
//!
//! # What is measured
//!
//! Everything is computed from brightness alone, without a model or a reference
//! image. See [`Metrics`] for the exact definition of each number.
//!
//! | Issue | Measured as |
//! |---|---|
//! | [`Issue::TooSmall`] | the shortest side in pixels |
//! | [`Issue::Blurry`] | how little detail an extra blur removes |
//! | [`Issue::Underexposed`] | how dark the brightest parts are |
//! | [`Issue::Overexposed`] | how bright the darkest parts are |
//! | [`Issue::LowContrast`] | the distance between both |
//! | [`Issue::Blocky`] | the visibility of the 8x8 grid that JPEG leaves |
//!
//! # What this is not
//!
//! Noise hides blur: strong grain from a dark scene adds the very detail that
//! the metric looks for, so a photo that is both blurry and noisy can pass. A
//! small photo that was enlarged is not detected reliably either.
//!
//! These are signal measurements, not taste. They cannot tell whether a photo
//! is well composed or shows the right thing, and a deliberate effect such as
//! fog or a shallow depth of field can look like a defect. Prefer asking the
//! person for another photo over rejecting one for good.
//!
//! # Features
//!
//! - `image-025` (default): [`Gate::check_image`] for `image` 0.25.
//!
//! Without it the crate has no dependencies and works on raw brightness buffers
//! through [`Luma`].
#![cfg_attr(docsrs, feature(doc_cfg))]

mod gate;
#[cfg(feature = "image-025")]
mod image_025;
mod luma;
mod metrics;

pub use gate::{Gate, Issue, Report};
pub use luma::Luma;
pub use metrics::Metrics;

#[cfg(all(doctest, feature = "image-025"))]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
