use crate::ecs::{
    World,
    entity::{Entity, EntityId},
    storage::EntityStorage,
};

/// Defines an entity builder. It's an intermediate
/// representation of an entity being spawned.
///
/// It contains a buildable entity itself and a mutable reference to the world
pub struct EntityBuilder<'a, E: EntityStorage> {
    entity: Entity,
    world: &'a mut World<E>,
}

impl<'a, E: EntityStorage> EntityBuilder<'a, E> {
    /// Creates a new entity builder
    pub(crate) fn new(world: &'a mut World<E>) -> Self {
        Self {
            entity: Entity::new(),
            world,
        }
    }

    /// Adds a component to an entity
    pub fn with<T: 'static>(mut self, a: T) -> Self {
        self.entity.insert_component(a);
        self
    }

    /// Removes a component from an entity
    pub fn without<T: 'static>(mut self) -> Self {
        self.entity.remove_component::<T>();
        self
    }

    /// Spawns an entity
    pub fn spawn(mut self) -> EntityId {
        self.world.spawn(std::mem::take(&mut self.entity))
    }
}
