use raylib::ffi::Color;

/// Defines a raylib window settings
#[derive(Clone, Copy)]
pub struct WindowSettings {
    pub title: &'static str,
    pub width: usize,
    pub height: usize,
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

/// Defines clock settings
#[derive(Clone, Copy)]
pub struct ClockSettings {
    pub ticks_per_second: f64,
}

/// Clock settings implementation
impl ClockSettings {
    /// Creates new clock settings
    pub const fn new(ticks_per_second: f64) -> Self {
        Self { ticks_per_second }
    }
}

/// Defines draw settings
#[derive(Clone, Copy)]
pub struct DrawSettings {
    pub background_color: Color,
}

/// Draw settings implementation
impl DrawSettings {
    /// Creates new draw settings
    pub const fn new(background_color: Color) -> Self {
        Self { background_color }
    }
}

/// Defines stage settings
#[derive(Clone, Copy)]
pub struct StageSettings {
    pub draw: DrawSettings,
}

/// Stage settings implementation
impl StageSettings {
    /// Creates new stage settings
    pub const fn new(draw: DrawSettings) -> Self {
        Self { draw }
    }
}

/// Defines debug settings
#[derive(Clone, Copy)]
pub struct DebugSettings;

/// Defines start engine settings
#[derive(Clone, Copy)]
pub struct Settings {
    pub clock: ClockSettings,
    pub window: WindowSettings,
    pub stage: StageSettings,
    pub debug: DebugSettings,
}

/// Settings implementation
impl Settings {
    /// Creates new window settings
    pub const fn new(
        clock: ClockSettings,
        window: WindowSettings,
        stage: StageSettings,
        debug: DebugSettings,
    ) -> Self {
        Self {
            clock,
            window,
            stage,
            debug,
        }
    }
}
