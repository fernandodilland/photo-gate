use std::{borrow::Cow, fmt};

/// A borrowed 8-bit greyscale image: rows from top to bottom, no padding.
#[derive(Clone)]
pub struct Luma<'a> {
    data: Cow<'a, [u8]>,
    width: usize,
    height: usize,
}

impl<'a> Luma<'a> {
    /// Wraps a buffer of brightness values, where 0 is black and 255 is white.
    ///
    /// Returns `None` if a side is zero or if `data` is not exactly
    /// `width * height` bytes long.
    ///
    /// ```
    /// use photo_gate::Luma;
    ///
    /// assert!(Luma::new(&[0; 6], 3, 2).is_some());
    /// assert!(Luma::new(&[0; 6], 3, 3).is_none());
    /// ```
    #[must_use]
    pub fn new(data: &'a [u8], width: u32, height: u32) -> Option<Self> {
        let (width, height) = (width as usize, height as usize);
        let expected = width.checked_mul(height)?;
        let data = Cow::Borrowed(data);
        (expected > 0 && data.len() == expected).then_some(Self {
            data,
            width,
            height,
        })
    }

    /// Width in pixels.
    #[must_use]
    pub fn width(&self) -> u32 {
        self.width as u32
    }

    /// Height in pixels.
    #[must_use]
    pub fn height(&self) -> u32 {
        self.height as u32
    }

    pub(crate) fn pixels(&self) -> &[u8] {
        &self.data
    }

    pub(crate) fn rows(&self) -> std::slice::ChunksExact<'_, u8> {
        self.data.chunks_exact(self.width)
    }

    /// The same image with rows and columns swapped.
    pub(crate) fn transposed(&self) -> Luma<'static> {
        let mut data = Vec::with_capacity(self.data.len());
        for x in 0..self.width {
            data.extend(self.data[x..].iter().step_by(self.width));
        }
        Luma {
            data: data.into(),
            width: self.height,
            height: self.width,
        }
    }

    /// Averages square groups of pixels until the longest side is at most
    /// `limit`, so that results do not depend on how many megapixels the camera
    /// has.
    pub(crate) fn reduced(&self, limit: usize) -> Luma<'_> {
        let step = self.width.max(self.height).div_ceil(limit);
        // Never average a narrow image away.
        let step = step.min(self.width).min(self.height);
        if step <= 1 {
            return Luma {
                data: Cow::Borrowed(&self.data),
                ..*self
            };
        }
        let (width, height) = (self.width / step, self.height / step);
        let mut sums = vec![0_u32; width * height];
        for (y, row) in self.rows().take(height * step).enumerate() {
            let line = &mut sums[y / step * width..][..width];
            for (sum, group) in line.iter_mut().zip(row.chunks_exact(step)) {
                *sum += group.iter().map(|p| u32::from(*p)).sum::<u32>();
            }
        }
        let area = (step * step) as u32;
        let data = sums
            .into_iter()
            .map(|s| ((s + area / 2) / area) as u8)
            .collect();
        Luma {
            data,
            width,
            height,
        }
    }
}

impl fmt::Debug for Luma<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Luma({}x{})", self.width, self.height)
    }
}
