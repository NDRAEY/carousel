//! This module defines a "glue" between `rapier2d` and engine's `ECS`.

pub mod contacts;
pub mod ctxt;
pub mod forces;
pub mod motion;
pub mod query;
pub mod state;
mod sync;

pub use crate::core::physics::ctxt::{PhysicsCtxt, PhysicsStepCtxt};
use crate::{
    ecs::entity::EntityId,
    stage::physics::{BodyKind, BodyShape},
};

/// Defines a single command for physics step context
#[derive(Clone, Debug)]
pub enum PhysicsCommand {
    /// Registers a body
    Body {
        id: EntityId,
        kind: BodyKind,
        is_sensor: bool,
        shape: BodyShape,
        restitution: f32,
        density: f32,
    },

    /// Performs a physics step
    Step,
}
