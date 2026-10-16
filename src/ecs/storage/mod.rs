pub mod hash;
pub mod nohash;

use crate::ecs::entity::{Entity, EntityId};
use std::collections::hash_map::{Iter, Keys};

/// Storage for the entities of a world.
///
/// Implementations own the entities and hand out [`EntityId`]s that
/// identify them for the lifetime of the storage.
pub trait EntityStorage {
    /// Stores `entity` and returns the [`EntityId`] assigned to it.
    ///
    /// The returned id stays valid for the lifetime of the storage.
    fn insert(&mut self, entity: Entity) -> EntityId;

    /// Removes an entity by the given `id`. Returns whether entity was removed
    fn remove(&mut self, id: &EntityId) -> bool;

    /// Returns a reference to the entity with the given `id`
    /// if id is valid and `None` otherwise
    fn get(&self, id: &EntityId) -> Option<&Entity>;

    /// Returns a mutable reference to the entity with the given `id`
    /// if id is valid and `None` otherwise
    fn get_mut(&mut self, id: &EntityId) -> Option<&mut Entity>;

    /// Returns whether entity id is valid and entity with this id exists
    fn contains(&self, id: &EntityId) -> bool;

    /// Returns an iterator over the entities
    fn iter(&self) -> Iter<'_, EntityId, Entity>;

    /// Returns an iterator over the entity keys
    fn keys(&self) -> Keys<'_, EntityId, Entity>;
}
