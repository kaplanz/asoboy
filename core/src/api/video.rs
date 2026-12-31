//! Video API.

/// Video interface.
pub trait Video {
    /// Video output resolution.
    const SIZE: Aspect;

    /// Pixel data.
    type Pixel: Pixel;

    /// Checks if a frame is ready to be rendered.
    ///
    /// While the display is enabled, this is true for exactly one cycle out of
    /// every 70,224.
    #[must_use]
    fn vsync(&self) -> bool;

    /// Gets the current video framebuffer.
    ///
    /// If called before [vsync](Video::vsync), the frame may be partially
    /// drawn.
    ///
    /// # Warning
    ///
    /// Wait for [vsync](Video::vsync) before using the framebuffer to ensure it
    /// contains valid data.
    #[must_use]
    fn frame(&self) -> &[Self::Pixel];
}

/// Video aspect ratio.
#[derive(Debug)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct Aspect {
    /// Width in pixels.
    pub wd: u16,
    /// Height in pixels.
    pub ht: u16,
}

impl Aspect {
    /// Depth in pixels.
    #[must_use]
    pub const fn depth(&self) -> usize {
        (self.wd as usize).saturating_mul(self.ht as usize)
    }
}

/// Pixel color data.
pub trait Pixel: Copy + Default {}

/// Video framebuffer.
pub type Frame<P> = Box<[P]>;
