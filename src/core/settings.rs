/// Defines a raylib window settings
pub struct WindowSettings {
    pub(crate) title: &'static str,
    pub(crate) width: usize,
    pub(crate) height: usize,
}

/// Window settings implementation
impl WindowSettings {
    /// Creates new window settings
    pub const fn new(title: &'static str, width: usize, height: usize) -> Self {
        Self {
            title,
            width,
            height,
        }
    }
}
