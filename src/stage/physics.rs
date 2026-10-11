use rapier2d::math::Vec2;

/// Defines a body shape
#[derive(Debug, PartialEq, Clone)]
pub enum BodyShape {
    Ball(f32),
    Cuboid(f32, f32),
    Capsule(f32, f32),
    Poly {
        vertices: Vec<Vec2>,
        indices: Option<Vec<[u32; 2]>>,
    },
}

/// Defines a body type
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum BodyKind {
    Dynamic,
    Fixed,
    Kinematic,
}

/// Defines a collider component
#[derive(Debug, PartialEq, Clone)]
pub struct Body {
    pub shape: BodyShape,
    pub kind: BodyKind,
    pub is_sensor: bool,
    pub restitution: f32,
    pub density: f32,
}

/// Body implementation
impl Body {
    /// Creates a new body
    pub fn new(
        shape: BodyShape,
        kind: BodyKind,
        is_sensor: bool,
        restitution: f32,
        density: f32,
    ) -> Self {
        Self {
            shape,
            kind,
            is_sensor,
            restitution,
            density,
        }
    }
}

/// Defines a force effect component
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Force(f32, f32);
