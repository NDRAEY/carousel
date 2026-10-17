use crate::ecs::{World, entity::EntityId, storage::EntityStorage};
use smallvec::SmallVec;
use std::any::TypeId;

/// Defines an entity components query.
/// Represenets a set of constraints queried entities must satisfy.
pub struct Query<'a, E: EntityStorage> {
    world: &'a World<E>,
    with: SmallVec<[TypeId; 2]>,
    without: SmallVec<[TypeId; 2]>,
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

    /// Creates a new query from a template
    pub(crate) fn from_template(world: &'a World<E>, template: &QueryTemplate) -> Self {
        Self {
            world,
            with: template.with.clone(),
            without: template.without.clone(),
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

/// Defines a template from what [`Query`] can be constructed
pub struct QueryTemplate {
    with: SmallVec<[TypeId; 2]>,
    without: SmallVec<[TypeId; 2]>,
}

impl QueryTemplate {
    /// Creates a new query template
    pub fn new() -> Self {
        Self {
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
}

/// Defines an entity components query.
/// Represenets a set of constraints, one of which queried enties must satisfy.
pub struct QueryAny<'a, E: EntityStorage> {
    world: &'a World<E>,
    one_of: SmallVec<[TypeId; 2]>,
}

impl<'a, E: EntityStorage> QueryAny<'a, E> {
    /// Creates a new any query
    pub(crate) fn new(world: &'a World<E>) -> Self {
        Self {
            world,
            one_of: SmallVec::new(),
        }
    }

    /// Creates a new query from a template
    pub(crate) fn from_template(world: &'a World<E>, template: &QueryAnyTemplate) -> Self {
        Self {
            world,
            one_of: template.one_of.clone(),
        }
    }

    /// Adds a component constraint to a set of constraints
    /// one of which queried entities must satisfy
    pub fn of<T: 'static>(mut self) -> Self {
        self.one_of.push(TypeId::of::<T>());
        self
    }

    /// Performs query request by solving constraints
    pub fn perform(self) -> Vec<EntityId> {
        self.world
            .entities
            .iter()
            .filter(|(_, e)| {
                for c in &self.one_of {
                    if e.has_component_by_id(*c) {
                        return true;
                    }
                }

                false
            })
            .map(|it| *it.0)
            .collect()
    }
}

/// Defines a template from what [`QueryAny`] can be constructed
pub struct QueryAnyTemplate {
    one_of: SmallVec<[TypeId; 2]>,
}

impl QueryAnyTemplate {
    /// Creates a new query template
    pub fn new() -> Self {
        Self {
            one_of: SmallVec::new(),
        }
    }

    /// Adds a component constraint to a set of constraints
    /// one of which queried entities must satisfy
    pub fn of<T: 'static>(mut self) -> Self {
        self.one_of.push(TypeId::of::<T>());
        self
    }
}
