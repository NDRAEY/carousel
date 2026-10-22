use crate::{ecs::entity::EntityId, physics::ctxt::PhysicsCtxt};
use rapier2d::geometry::ContactPair;

/// Query functions for physics context implementation
impl PhysicsCtxt {
    /// Returns whether there is a intersection between physical bodies
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn intersects(&mut self, a: EntityId, b: EntityId) -> bool {
        let a = self
            .handles
            .get(&a)
            .unwrap_or_else(|| panic!("entity with id `{}` is not a physics body", a.0));
        let b = self
            .handles
            .get(&b)
            .unwrap_or_else(|| panic!("entity with id `{}` is not a physics body", b.0));

        self.world.narrow_phase.intersection_pair(a.col, b.col) == Some(true)
    }

    /// Returns whether there is a collision between physical bodies
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn collides(&mut self, a: EntityId, b: EntityId) -> bool {
        let a = self
            .handles
            .get(&a)
            .unwrap_or_else(|| panic!("entity with id `{}` is not a physics body", a.0));
        let b = self
            .handles
            .get(&b)
            .unwrap_or_else(|| panic!("entity with id `{}` is not a physics body", b.0));

        self.world
            .narrow_phase
            .contact_pair(a.col, b.col)
            .map_or(false, |c| c.has_any_active_contact())
    }

    /// Returns a contact pair between physical bodies
    ///
    /// If this returns None, there is no contact between the two colliders.
    /// If this returns Some, then there may be a contact between the two colliders.
    /// Check the result `ContactPair::has_any_active_contact`
    /// method to see if there is an actual contact.
    ///
    /// # Panics
    /// Panics if one or more entities are not a physics bodies
    ///
    pub fn contact_pair(&mut self, a: EntityId, b: EntityId) -> Option<ContactPair> {
        let a = self
            .handles
            .get(&a)
            .expect(&format!("entity with id `{}` is not a physics body", a.0));
        let b = self
            .handles
            .get(&b)
            .expect(&format!("entity with id `{}` is not a physics body", b.0));

        self.world.narrow_phase.contact_pair(a.col, b.col).cloned()
    }

    /// Returns all of the entities specified one intersects with
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn intersections(&mut self, id: EntityId) -> Vec<EntityId> {
        let handle = self
            .handles
            .get(&id)
            .expect(&format!("entity with id `{}` is not a physics body", id.0));

        let mut result = Vec::new();
        for pair in self.world.narrow_phase.intersection_pairs_with(handle.col) {
            if pair.2 {
                let handle = if pair.0 == handle.col { pair.1 } else { pair.0 };
                if let Some(entity) = self.collider_to_entity.get(&handle) {
                    result.push(*entity)
                }
            }
        }

        result
    }

    /// Returns all of the entities specified one collides with
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn collisions(&mut self, id: EntityId) -> Vec<EntityId> {
        let handle = self
            .handles
            .get(&id)
            .expect(&format!("entity with id `{}` is not a physics body", id.0));

        let mut result = Vec::new();
        for pair in self.world.narrow_phase.contact_pairs_with(handle.col) {
            let handle = if pair.collider1 == handle.col {
                pair.collider2
            } else {
                pair.collider1
            };
            if let Some(entity) = self.collider_to_entity.get(&handle) {
                result.push(*entity)
            }
        }

        result
    }
}
