pub mod builder;
pub mod query;

use std::any::TypeId;

use crate::ecs::component::RawComponent;

/// A container for an entity's components.
///
/// An entity holds at most one component of each type.
/// Components are stored type-erased and looked up by their `TypeId`.
#[derive(Default)]
pub struct Entity {
    /// Type-erased components attached to this entity.
    components: Vec<RawComponent>,
}

impl Entity {
    /// Creates an empty entity.
    pub fn new() -> Self {
        Self {
            // Entities usually hold only a few components,
            // so a small preallocation avoids early reallocations.
            components: Vec::with_capacity(4),
        }
    }

    /// Adds a component if component with this type is not already exists.
    /// Returns whether the component was added.
    pub(crate) fn insert_component<T: 'static>(&mut self, component: T) -> bool {
        if self.components.iter().any(|c| c.has_type::<T>()) {
            false
        } else {
            self.components.push(RawComponent::new(component));
            true
        }
    }

    /// Removes a component if component with this type is exists.
    /// Returns whether the component was removed.
    pub(crate) fn remove_component<T: 'static>(&mut self) -> bool {
        if let Some(idx) = self.components.iter().position(|c| c.has_type::<T>()) {
            self.components.remove(idx);
            true
        } else {
            false
        }
    }

    /// Returns whether the entity has component.
    pub(crate) fn has_component<T: 'static>(&self) -> bool {
        self.components.iter().find(|c| c.has_type::<T>()).is_some()
    }

    /// Returns whether the entity has component by it's type id.
    pub(crate) fn has_component_by_id(&self, id: TypeId) -> bool {
        self.components.iter().find(|c| c.has_type_id(id)).is_some()
    }

    /// Returns immutable reference to a component if component exists.
    pub(crate) fn get_component<T: 'static>(&self) -> Option<&T> {
        self.components
            .iter()
            .find(|c| c.has_type::<T>())
            // Safety: `has_type` guarantees type safety
            .and_then(|it| unsafe { it.cast() })
    }

    /// Returns mutable reference to a component if component exists.
    pub(crate) fn get_component_mut<T: 'static>(&mut self) -> Option<&mut T> {
        self.components
            .iter_mut()
            .find(|c| c.has_type::<T>())
            // Safety: `has_type` guarantees type safety
            .and_then(|it| unsafe { it.cast_mut() })
    }
}

/// Uniqiue identifier for entity
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Default)]
pub struct EntityId(pub(crate) usize);
impl nohash_hasher::IsEnabled for EntityId {}

#[cfg(test)]
mod tests {
    use crate::ecs::entity::Entity;

    #[test]
    fn tests_add_component() {
        let mut entity = Entity::new();
        entity.insert_component("hello".to_string());
        let component = entity.get_component::<String>().unwrap();
        assert_eq!(component, "hello")
    }

    #[test]
    fn tests_remove_component() {
        let mut entity = Entity::new();
        entity.insert_component("hello".to_string());
        let _ = entity.remove_component::<String>();
        let component = entity.get_component::<String>();
        assert_eq!(component, None)
    }

    #[test]
    fn tests_has_component() {
        let mut entity = Entity::new();
        entity.insert_component("hello".to_string());
        assert!(entity.has_component::<String>())
    }

    #[test]
    fn tests_get_component() {
        let mut entity = Entity::new();
        entity.insert_component(123);
        let component = entity.get_component::<i32>().unwrap();
        assert_eq!(*component, 123)
    }

    #[test]
    fn tests_get_mut_component() {
        let mut entity = Entity::new();
        let vec = vec![1, 2, 3];
        entity.insert_component(vec);
        let component = entity.get_component_mut::<Vec<i32>>().unwrap();
        component.push(4);
        assert_eq!(component.clone(), [1, 2, 3, 4])
    }
}
