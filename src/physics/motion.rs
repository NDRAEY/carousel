use crate::{ecs::entity::EntityId, physics::ctxt::PhysicsCtxt};
use rapier2d::math::{Pose2, Vec2};

/// Motion functions for physics context implementation
impl PhysicsCtxt {
    /// Sets how fast this body is moving (linear velocity).
    /// This directly sets the body’s velocity without applying forces.
    ///
    /// # Use for:
    /// - Player character movement
    /// - Kinematic object control
    /// - Ping pong ball
    /// - Instantly changing an object’s speed
    ///
    /// For physics-based movement, consider using `apply_impulse()` or `add_force()`
    /// instead for more realistic behavior.
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn set_velocity(&mut self, id: EntityId, vel: (f32, f32)) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.set_linvel(Vec2::new(vel.0, vel.1), true);
    }

    /// Sets angular velocity of a body in radians.
    /// Physics body will be woken up if it was put to sleep because it did not move for a while.
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn set_angular_velocity(&mut self, id: EntityId, vel: f32) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.set_angvel(vel, true);
    }

    /// Returns current linear velocity (speed and direction of movement).
    /// This is how fast the body is moving in units per second.
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn get_velocity(&mut self, id: EntityId) -> (f32, f32) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        let vel = rb.linvel();
        (vel.x, vel.y)
    }

    /// Returns angular velocity of a body in radians
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn get_angular_velocity(&mut self, id: EntityId) -> f32 {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.angvel()
    }

    /// Teleports this body to a new position and rotation (in radians) (ignoring physics).
    ///
    /// ⚠️ Warning: Instantly moves the body without checking for collisions!
    /// For position-based kinematic bodies, this also resets their interpolated velocity to zero.
    /// Use for respawning, level transitions, or resetting positions.
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn set_position(&mut self, id: EntityId, pos: (f32, f32), rot: f32) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.set_position(Pose2::new(Vec2::new(pos.0, pos.1), rot), true);
    }

    /// Teleports this body to a new position and rotation (ignoring physics).
    ///
    /// ⚠️ Warning: Instantly moves the body without checking for collisions!
    /// For position-based kinematic bodies, this also resets their interpolated velocity to zero.
    /// Use for respawning, level transitions, or resetting positions.
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn set_pose(&mut self, id: EntityId, pose: Pose2) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.set_position(pose, true);
    }

    /// The current position (translation + rotation) of this physics body in world space.
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn get_position(&mut self, id: EntityId) -> Pose2 {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        *rb.position()
    }
}
