use crate::ecs::{World, entity::EntityId, storage::EntityStorage};
use smallvec::SmallVec;
use std::any::TypeId;

/// Defines an entity components query.
/// Represenets a set of constraints queried entities must satisfy.
pub struct Query<'a, E: EntityStorage> {
    with: SmallVec<[TypeId; 2]>,
    without: SmallVec<[TypeId; 2]>,
    world: &'a World<E>,
}

impl<'a, E: EntityStorage> Query<'a, E> {
    /// Creates a new query
    pub(crate) fn new(world: &'a World<E>) -> Self {
        Self {
            world,
            with: SmallVec::new(),
            without: SmallVec::new(),
        }
    }

    /// Adds a component entity must contains constraint
    pub fn with<T: 'static>(mut self) -> Self {
        self.with.push(TypeId::of::<T>());
        self
    }

    /// Adds a component entity must not contains constraint
    pub fn without<T: 'static>(mut self) -> Self {
        self.without.push(TypeId::of::<T>());
        self
    }

    /// Performs query request by solving constraints
    pub fn perform(self) -> Vec<EntityId> {
        self.world
            .entities
            .iter()
            .filter(|(_, e)| {
                for c in &self.with {
                    if !e.has_component_by_id(*c) {
                        return false;
                    }
                }

                for c in &self.without {
                    if e.has_component_by_id(*c) {
                        return false;
                    }
                }

                true
            })
            .map(|it| *it.0)
            .collect()
    }
}
