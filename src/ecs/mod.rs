pub mod bundle;
pub mod component;
pub mod entity;
pub mod storage;

use crate::ecs::{
    bundle::Bundle,
    entity::{Entity, EntityId},
    storage::{EntityStorage, nohash::NoHashEntityStorage},
};

/// Defines a world in ECS: a bag of entities with components
pub struct World<E: EntityStorage = NoHashEntityStorage> {
    entities: E,
}

/// World implementation
impl<E: EntityStorage> World<E> {
    /// Creates new world
    pub fn new(entities: E) -> Self {
        Self { entities }
    }

    /// Spawns fresh entity with a bundle of components
    /// and returns it's id
    pub fn spawn<B>(&mut self, bundle: B) -> EntityId
    where
        B: Bundle,
    {
        // Preparing entity
        let mut entity = Entity::new();
        bundle.insert(&mut entity);

        // Inserting entity
        self.entities.insert(entity)
    }

    /// Spawns fresh entity with no components
    /// and returns it's id
    pub fn empty(&mut self) -> EntityId {
        self.entities.insert(Entity::new())
    }

    /// Despawns entity by it's id if it exists.
    /// Returns whether entity was despawned,
    pub fn despawn(&mut self, id: EntityId) -> bool {
        self.entities.remove(&id)
    }

    /// Queries entities by checking that entity has all of components.
    /// Returns iterator of found entities (their IDs)
    pub fn query<B>(&self) -> impl Iterator<Item = EntityId>
    where
        B: Bundle,
    {
        self.entities
            .iter()
            .filter(|(_, e)| B::contains_all(e))
            .map(|(id, _)| id)
            .copied()
    }

    /// Queries entities by checking that entity has component.
    /// Returns iterator of found entities (their IDs)
    pub fn query_one<T: 'static>(&self) -> impl Iterator<Item = EntityId> {
        self.entities
            .iter()
            .filter(|(_, e)| e.has_component::<T>())
            .map(|(id, _)| id)
            .copied()
    }

    /// Queries entities by checking that entity has any of components.
    /// Returns iterator of found entities (their IDs)
    pub fn query_any<B>(&self) -> impl Iterator<Item = EntityId>
    where
        B: Bundle,
    {
        self.entities
            .iter()
            .filter(|(_, e)| B::contains_any(e))
            .map(|(id, _)| id)
            .copied()
    }

    /// Queries entities by checking that entity has not any of components.
    /// Returns iterator of found entities (their IDs)
    pub fn query_without<B>(&self) -> impl Iterator<Item = EntityId>
    where
        B: Bundle,
    {
        self.entities
            .iter()
            .filter(|(_, e)| !B::contains_any(e))
            .map(|(id, _)| id)
            .copied()
    }

    /// Queries entities by checking that entity has not component.
    /// Returns iterator of found entities (their IDs)
    pub fn query_one_without<T: 'static>(&self) -> impl Iterator<Item = EntityId> {
        self.entities
            .iter()
            .filter(|(_, e)| !e.has_component::<T>())
            .map(|(id, _)| id)
            .copied()
    }

    /// Inserts component to an entity by id if it exists
    /// Returns whether new component was added.
    pub fn insert<T: 'static>(&mut self, id: EntityId, component: T) -> bool {
        if let Some(entity) = self.entities.get_mut(&id) {
            entity.insert_component(component)
        } else {
            false
        }
    }

    /// Inserts a bundle of components to an entity by id if it exists
    /// Returns whether any of components were added.
    pub fn insert_bundle<B>(&mut self, id: EntityId, bundle: B) -> bool
    where
        B: Bundle,
    {
        if let Some(entity) = self.entities.get_mut(&id) {
            bundle.insert(entity)
        } else {
            false
        }
    }

    /// Removes component from an entity by id if it exists
    /// Returns whether a component was removed.
    pub fn remove<T: 'static>(&mut self, id: EntityId) -> bool {
        if let Some(entity) = self.entities.get_mut(&id) {
            entity.remove_component::<T>()
        } else {
            false
        }
    }

    /// Removes component from an entity by id if it exists
    /// Returns whether any of component were removed.
    pub fn remove_bundle<B>(&mut self, id: EntityId) -> bool
    where
        B: Bundle,
    {
        if let Some(entity) = self.entities.get_mut(&id) {
            B::remove(entity)
        } else {
            false
        }
    }

    /// Returns reference to component from an entity if it
    /// exists by id and component type.
    pub fn get<T: 'static>(&self, id: EntityId) -> Option<&T> {
        if let Some(entity) = self.entities.get(&id) {
            entity.get_component::<T>()
        } else {
            None
        }
    }

    /// Returns mutable reference to component from an entity if it
    /// exists by id and component type.
    pub fn get_mut<T: 'static>(&mut self, id: EntityId) -> Option<&mut T> {
        if let Some(entity) = self.entities.get_mut(&id) {
            entity.get_component_mut()
        } else {
            None
        }
    }

    /// Returns whether entity has a component
    pub fn has<T: 'static>(&self, id: EntityId) -> bool {
        if let Some(entity) = self.entities.get(&id) {
            entity.has_component::<T>()
        } else {
            false
        }
    }

    /// Returns all the entity id's
    pub fn all(&self) -> impl Iterator<Item = EntityId> {
        self.entities.keys().copied()
    }

    /// Returns whether entity with specified id exists
    pub fn alive(&self, id: EntityId) -> bool {
        self.entities.contains(&id)
    }
}

/// Default implementation
impl Default for World<NoHashEntityStorage> {
    /// Returns world with entities storage default to `NoHashEntityStorage`
    fn default() -> Self {
        Self {
            entities: NoHashEntityStorage::new(),
        }
    }
}

/// World tests
#[cfg(test)]
mod tests {
    use crate::ecs::World;

    #[test]
    fn test_0() {
        let mut world = World::default();
        let house = world.spawn(("№14", 123));
        assert_eq!(world.get::<&str>(house), Some(&"№14"))
    }

    #[test]
    fn test_1() {
        struct Building {
            pub number: String,
        }
        let mut world = World::default();
        let house = world.spawn(());
        let _ = world.insert(
            house,
            Building {
                number: "№14".to_string(),
            },
        );
        world.get_mut::<Building>(house).unwrap().number = "№15".to_string();
        assert_eq!(&world.get::<Building>(house).unwrap().number, "№15")
    }

    #[test]
    fn test_2() {
        let mut world = World::default();
        let _ = world.spawn(("№14",));
        let _ = world.spawn(("№14", 14));
        assert_eq!(world.query::<(i32,)>().collect::<Vec<_>>().len(), 1);
    }

    #[test]
    fn test_3() {
        let mut world = World::default();
        let a = world.spawn(("№14",));
        assert!(world.alive(a));
    }

    #[test]
    fn test_4() {
        let mut world = World::default();
        let a = world.empty();
        world.insert_bundle(a, (123, 0.2));
        assert_eq!(world.query::<(i32, f64)>().collect::<Vec<_>>().len(), 1);
    }

    #[test]
    fn test_5() {
        let mut world = World::default();
        let a = world.empty();
        world.insert_bundle(a, (123, 0.2, "hello", true));
        world.remove_bundle::<(&str, bool)>(a);
        assert_eq!(world.query::<(bool,)>().collect::<Vec<_>>().len(), 0);
    }

    #[test]
    fn test_6() {
        let mut world = World::default();
        let a = world.empty();
        world.insert_bundle(a, (123, 0.2, "hello", true));
        world.remove::<&str>(a);
        assert_eq!(world.query::<(bool,)>().collect::<Vec<_>>().len(), 1);
    }

    #[test]
    fn test_7() {
        let mut world = World::default();
        let _ = world.spawn((10, "hello"));
        assert_eq!(
            world.query_any::<(bool, &str)>().collect::<Vec<_>>().len(),
            1
        )
    }
}
