/// Defines a body shape
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum BodyShape {
    Ball(f32),
    Cuboid(f32, f32),
}

/// Defines a collider component
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Body {
    pub(crate) shape: BodyShape,
    pub(crate) is_fixed: bool,
    pub(crate) is_sensor: bool,
    pub(crate) restitution: f32,
    pub(crate) density: f32,
}

/// Body implementation
impl Body {
    /// Creates a new body
    pub fn new(
        shape: BodyShape,
        is_fixed: bool,
        is_sensor: bool,
        restitution: f32,
        density: f32,
    ) -> Self {
        Self {
            shape,
            is_fixed,
            is_sensor,
            restitution,
            density,
        }
    }
}
