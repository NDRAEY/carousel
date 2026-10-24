use crate::draw::color::Color;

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

/// Default implementation for clock settings
impl Default for ClockSettings {
    fn default() -> Self {
        Self {
            ticks_per_second: 60.0,
        }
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

/// Defines physics settings
#[derive(Clone, Copy)]
pub struct PhysicsSettings {
    pub gravity: (f32, f32),
    pub dt: f32,
}

/// Physics settings implementation
impl PhysicsSettings {
    /// Creates new physics settings
    pub fn new(gravity: (f32, f32), dt: f32) -> Self {
        Self { gravity, dt }
    }
}

/// Default implementation for physics settings
impl Default for PhysicsSettings {
    fn default() -> Self {
        Self {
            gravity: (0.0, 9.81),
            dt: 1.0 / 6.0,
        }
    }
}

/// Defines start engine settings
#[derive(Clone, Copy)]
pub struct Settings {
    pub clock: ClockSettings,
    pub window: WindowSettings,
    pub stage: StageSettings,
    pub physics: PhysicsSettings,
    pub debug: DebugSettings,
}

/// Settings implementation
impl Settings {
    /// Creates new window settings
    pub const fn new(
        clock: ClockSettings,
        window: WindowSettings,
        stage: StageSettings,
        physics: PhysicsSettings,
        debug: DebugSettings,
    ) -> Self {
        Self {
            clock,
            window,
            stage,
            physics,
            debug,
        }
    }
}
