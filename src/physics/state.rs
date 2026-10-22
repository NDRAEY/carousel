use crate::{ecs::entity::EntityId, physics::ctxt::PhysicsCtxt};

/// State functions for physics context implementation
impl PhysicsCtxt {
    /// Locks entity rotations
    ///
    /// When locked, the body cannot rotate at all (useful for keeping objects upright).
    /// Use for characters that shouldn’t tip over, or objects that should only slide.
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn lock_rotations(&mut self, id: EntityId) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.lock_rotations(true, true);
    }

    /// Unlocks entity rotations
    ///
    /// When locked, the body cannot rotate at all (useful for keeping objects upright).
    /// Use for characters that shouldn’t tip over, or objects that should only slide.
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn unlock_rotations(&mut self, id: EntityId) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.lock_rotations(false, true);
    }

    /// Toggles entity rotations lock
    ///
    /// When locked, the body cannot rotate at all (useful for keeping objects upright).
    /// Use for characters that shouldn’t tip over, or objects that should only slide.
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn toggle_rotations(&mut self, id: EntityId) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.lock_rotations(!rb.is_rotation_locked(), true);
    }

    /// Returns whether entity rotations are locked
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn is_rotations_locked(&mut self, id: EntityId) -> bool {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.is_rotation_locked()
    }

    /// Forces a physics body to sleep immediately (stop simulating it).
    ///
    /// Sleeping bodies are excluded from physics simulation until disturbed.
    /// Use to manually deactivate bodies you know won’t move for a while.
    ///
    /// The body will auto-wake if:
    /// = Hit by a moving object
    /// - Connected via joint to a moving body
    /// - Manually woken with `wake_up()`
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn sleep(&mut self, id: EntityId) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.sleep();
    }

    /// Wakes up a physics body body if it’s sleeping,
    /// making it active in the simulation.
    ///
    /// # Parameters
    /// `strong` - If true, guarantees the body stays awake for multiple frames.
    /// If false, it might sleep again immediately if conditions are met.
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn wake_up(&mut self, id: EntityId, strong: bool) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.wake_up(strong);
    }

    /// Returns whether physics body is sleeping
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn is_sleeping(&mut self, id: EntityId) -> bool {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.is_sleeping()
    }
}
