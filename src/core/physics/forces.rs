use crate::{core::physics::PhysicsCtxt, ecs::entity::EntityId};
use rapier2d::math::Vec2;

/// Forces functions for physics context implementation
impl PhysicsCtxt {
    /// Applies a continuous force to this body (like thrust, wind, or magnets).
    /// Unlike apply_impulse() which is instant, a force is applied continuously over time.
    /// Successive calls to add_force() accumulate.
    ///
    /// # Use for:
    /// - Rocket/jet thrust
    /// - Wind or water currents
    /// - Magnetic/gravity fields
    /// - Continuous pushing/pulling
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn add_force(&mut self, id: EntityId, force: (f32, f32)) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.add_force(Vec2::new(force.0, force.1), true);
    }

    /// Applies force at a specific point on the body (creates both force and torque).
    ///
    /// When you push an object off-center, it both moves AND spins. This method handles both effects.
    /// The force creates linear acceleration, and the offset from center-of-mass creates torque.
    ///
    /// # Use for:
    /// - Forces applied at contact points
    /// - Explosions at specific locations
    /// - Pushing objects.
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn add_force_at(&mut self, id: EntityId, point: (f32, f32), force: (f32, f32)) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.add_force_at_point(
            Vec2::new(force.0, force.1),
            Vec2::new(point.0, point.1),
            true,
        );
    }

    /// Instantly changes the velocity by applying an impulse (like a kick or explosion).
    /// An impulse is an instant change in momentum.
    /// Think of it as a “one-time push” that immediately affects velocity.
    ///
    /// # Use for:
    /// - Jumping (apply upward impulse)
    /// - Explosions pushing objects away
    /// - Getting hit by something
    /// - Launching projectiles
    ///
    /// The effect depends on the body’s mass - heavier objects will be affected less by the same impulse.
    /// For continuous forces (like rocket thrust or wind), use `add_force()` instead.
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn apply_impulse(&mut self, id: EntityId, impulse: (f32, f32)) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.apply_impulse(Vec2::new(impulse.0, impulse.1), true);
    }

    /// Applies impulse at a specific point on the body
    /// (creates both linear and angular effects).
    /// Like add_force_at_point() but instant instead of continuous.
    ///
    /// When you hit an object off-center,
    /// it both flies away AND spins - this method handles both.
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn apply_impulse_at(&mut self, id: EntityId, point: (f32, f32), impulse: (f32, f32)) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.apply_impulse_at_point(
            Vec2::new(impulse.0, impulse.1),
            Vec2::new(point.0, point.1),
            true,
        );
    }

    /// Applies a continuous rotational force (torque) to spin this body.
    /// Like `add_force()` but for rotation. Successive calls accumulate, and the torque
    /// is not cleared automatically (see reset_torques()).
    ///
    /// positive = counter-clockwise, negative = clockwise.
    /// Only affects dynamic bodies.
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn add_torque(&mut self, id: EntityId, torque: f32) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.add_torque(torque, true);
    }

    /// Applies an angular impulse at the center-of-mass of this rigid-body.
    /// The impulse is applied right away, changing the angular velocity.
    /// This does nothing on non-dynamic bodies.
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn apply_torque_impulse(&mut self, id: EntityId, torque: f32) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.apply_torque_impulse(torque, true);
    }
}
