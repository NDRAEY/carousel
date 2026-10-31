use crate::{
    assets::id::{AnimationId, AudioId, TextureId},
    draw::color::Color,
};

/// Defines a position component
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Position(pub i32, pub i32);

/// Defines a rotation component
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Rotation(pub f32);

/// Defines a scale rotation
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Scale(pub f32);

impl Scale {
    /// Creates [`Scale`] from defined sizes.
    ///
    /// For example to scale an image from 320x240 to 1280x720 by width you can use:
    /// ```rust
    /// Scale::from_sizes(320, 1280)
    /// ```
    pub fn from_sizes(before: u32, after: u32) -> Self {
        Self((after as f32) / (before as f32))
    }
}

/// Defines a render order component
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Order(pub usize);

/// Defines a shape kind
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum ShapeKind {
    Rect {
        width: i32,
        height: i32,
    },
    Triangle {
        v1: (i32, i32),
        v2: (i32, i32),
        v3: (i32, i32),
    },
    Poly {
        sides: i32,
        radius: f32,
    },
    Circle(f32),
}

/// Defines a shape component
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Shape(pub ShapeKind, pub Color);

/// Defines a sprite component
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Sprite(pub TextureId);

/// Defines an animation puppet component
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Puppet {
    pub animation: AnimationId,
    pub frame: usize,
}

/// Defines a line component
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Line {
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
    pub thick: f32,
    pub color: Color,
}

/// Defines an sound component
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Audio(pub AudioId);
