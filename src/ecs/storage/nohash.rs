use crate::{
    ecs::{
        entity::{Entity, EntityId},
        storage::EntityStorage,
    },
    util::NoHashMap,
};
use nohash_hasher::BuildNoHashHasher;
use std::collections::hash_map::{Iter, Keys};

/// Storage for the entities based on [`NoHashMap`]
pub struct NoHashEntityStorage {
    next_entity_id: usize,
    entities: NoHashMap<EntityId, Entity>,
}

impl NoHashEntityStorage {
    /// Creates new entity storage
    pub fn new() -> Self {
        Self {
            next_entity_id: 0,
            entities: NoHashMap::with_hasher(BuildNoHashHasher::default()),
        }
    }
}

impl EntityStorage for NoHashEntityStorage {
    fn insert(&mut self, entity: Entity) -> EntityId {
        let id = EntityId(self.next_entity_id);
        self.entities.insert(id, entity);

        // Updating next entity id
        self.next_entity_id += 1;
        id
    }

    fn remove(&mut self, id: &EntityId) -> bool {
        self.entities.remove(id).is_some()
    }

    fn get(&self, id: &EntityId) -> Option<&Entity> {
        self.entities.get(id)
    }

    fn get_mut(&mut self, id: &EntityId) -> Option<&mut Entity> {
        self.entities.get_mut(id)
    }

    fn contains(&self, id: &EntityId) -> bool {
        self.entities.contains_key(id)
    }

    fn iter(&self) -> Iter<'_, EntityId, Entity> {
        self.entities.iter()
    }

    fn keys(&self) -> Keys<'_, EntityId, Entity> {
        self.entities.keys()
    }
}
