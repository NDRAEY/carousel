pub mod component;
pub mod entity;
pub mod storage;

use crate::ecs::{
    entity::{
        Entity, EntityId,
        builder::EntityBuilder,
        query::{Query, QueryAny, QueryAnyTemplate, QueryTemplate},
    },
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

    /// Creates an entity builder
    pub fn entity<'a>(&'a mut self) -> EntityBuilder<'a, E> {
        EntityBuilder::new(self)
    }

    /// Spawns an entity and returns it's id
    pub(super) fn spawn(&mut self, entity: Entity) -> EntityId {
        self.entities.insert(entity)
    }

    /// Despawns entity by it's id if it exists.
    /// Returns whether entity was despawned,
    pub fn despawn(&mut self, id: EntityId) -> bool {
        self.entities.remove(&id)
    }

    /// Creates a new [`Query`] and returns it
    pub fn query<'a>(&'a self) -> Query<'a, E> {
        Query::new(self)
    }

    /// Creates a new [`Query`]  and returns it
    pub fn query_from_template<'a, 'b>(&'a self, template: &'b QueryTemplate) -> Query<'a, E> {
        Query::from_template(self, template)
    }

    /// Creates a new [`QueryAny`] and returns it
    pub fn query_any<'a>(&'a self) -> QueryAny<'a, E> {
        QueryAny::new(self)
    }

    /// Creates a new [`QueryAny`] and returns it
    pub fn query_any_from_template<'a, 'b>(
        &'a self,
        template: &'b QueryAnyTemplate,
    ) -> QueryAny<'a, E> {
        QueryAny::from_template(self, template)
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

    /// Removes component from an entity by id if it exists
    /// Returns whether a component was removed.
    pub fn remove<T: 'static>(&mut self, id: EntityId) -> bool {
        if let Some(entity) = self.entities.get_mut(&id) {
            entity.remove_component::<T>()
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
    use crate::ecs::{
        World,
        entity::query::{QueryAnyTemplate, QueryTemplate},
    };

    #[test]
    fn test_get_component() {
        let mut world = World::default();
        let house = world.entity().with("№14").with(123).spawn();
        assert_eq!(world.get::<&str>(house), Some(&"№14"))
    }

    #[test]
    fn test_get_mut_component() {
        struct Building {
            pub number: String,
        }
        let mut world = World::default();
        let house = world.entity().spawn();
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
    fn test_simple_query() {
        let mut world = World::default();
        let _ = world.entity().with("№14").spawn();
        let _ = world.entity().with("№14").with(14).spawn();
        assert_eq!(world.query().with::<i32>().perform().len(), 1);
    }

    #[test]
    fn test_entity_alive() {
        let mut world = World::default();
        let a = world.entity().with("№14").spawn();
        assert!(world.alive(a));
    }

    #[test]
    fn test_query_without() {
        let mut world = World::default();
        let _ = world.entity().with(123).with(3.0).spawn();
        let _ = world.entity().with(123).with(2.0).with(true).spawn();
        assert_eq!(
            world
                .query()
                .with::<i32>()
                .with::<f64>()
                .without::<bool>()
                .perform()
                .len(),
            1
        );
    }

    #[test]
    fn test_query_template() {
        let mut world = World::default();
        let _ = world.entity().with(123).with(3.0).spawn();
        let _ = world.entity().with(123).with(2.0).with(true).spawn();
        let template = QueryTemplate::new()
            .with::<i32>()
            .with::<f64>()
            .without::<bool>();
        assert_eq!(world.query_from_template(&template).perform().len(), 1);
    }

    #[test]
    fn test_query_any() {
        let mut world = World::default();
        let _ = world.entity().with(123).spawn();
        let _ = world.entity().with(2.0).with(true).spawn();
        assert_eq!(world.query_any().of::<i32>().of::<f64>().perform().len(), 2);
    }

    #[test]
    fn test_query_any_template() {
        let mut world = World::default();
        let _ = world.entity().with(123).spawn();
        let _ = world.entity().with(true).spawn();
        let template = QueryAnyTemplate::new().of::<i32>().of::<bool>();
        assert_eq!(world.query_any_from_template(&template).perform().len(), 2);
    }
}
