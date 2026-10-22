use crate::assets::id::TextureId;
use raylib::ffi::Color;

/// Defines a single command for drawing context
#[derive(Debug, Clone)]
pub enum DrawCommand {
    /// Clears a background with specified color
    ClearBackground(Color),

    /// Draws a rect
    Rect {
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        rotation: f32,
        color: Color,
    },

    /// Draws a triangle
    Triangle {
        v1: (i32, i32),
        v2: (i32, i32),
        v3: (i32, i32),
        color: Color,
    },

    /// Draws a polygon
    Poly {
        x: i32,
        y: i32,
        sides: i32,
        radius: f32,
        rotation: f32,
        color: Color,
    },

    /// Draws a circle
    Circle {
        center_x: i32,
        center_y: i32,
        radius: f32,
        color: Color,
    },

    /// Draws a texture
    Texture {
        x: i32,
        y: i32,
        scale: f32,
        rotation: f32,
        id: TextureId,
    },

    /// Draws a line
    Line {
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        thick: f32,
        color: Color,
    },
}
