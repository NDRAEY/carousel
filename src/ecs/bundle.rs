use crate::ecs::entity::Entity;

/// Defines a dynamic bundle of components
pub trait Bundle: Sized {
    /// Inserts all components to an entity.
    /// Returns whether any of components were added
    fn insert(self, _entity: &mut Entity) -> bool {
        false
    }

    /// Removes all components from an entity entity.
    /// Returns whether any of components were added
    fn remove(_entity: &mut Entity) -> bool {
        false
    }

    /// Checks that bundle contains all of entity's components
    fn contains_all(_entity: &Entity) -> bool {
        false
    }

    /// Checks that bundle contains any of entity's components
    fn contains_any(_entity: &Entity) -> bool {
        false
    }
}

//// Bundle implementation for different tuple sizes
macro_rules! impl_bundle {
    ($($T:ident : $i:tt),+) => {
        impl<$($T: 'static),+> Bundle for ($($T,)+) {
            fn insert(self, entity: &mut Entity) -> bool {
                $(
                    entity.insert_component(self.$i)
                )&&+
            }
            fn remove(entity: &mut Entity) -> bool {
                $(
                    entity.remove_component::<$T>()
                )&&+
            }
            fn contains_all(entity: &Entity) -> bool {
                $(
                    entity.has_component::<$T>()
                )&&+
            }
            fn contains_any(entity: &Entity) -> bool {
                $(
                    entity.has_component::<$T>()
                )||+
            }
        }
    };
}

impl_bundle!(A: 0);
impl_bundle!(A: 0, B: 1);
impl_bundle!(A: 0, B: 1, C: 2);
impl_bundle!(A: 0, B: 1, C: 2, D: 3);
impl_bundle!(A: 0, B: 1, C: 2, D: 3, E: 4);
impl_bundle!(A: 0, B: 1, C: 2, D: 3, E: 4, F: 5);
impl_bundle!(A: 0, B: 1, C: 2, D: 3, E: 4, F: 5, G: 6);
impl_bundle!(A: 0, B: 1, C: 2, D: 3, E: 4, F: 5, G: 6, K: 7);
impl_bundle!(A: 0, B: 1, C: 2, D: 3, E: 4, F: 5, G: 6, K: 7, M: 8);
impl_bundle!(A: 0, B: 1, C: 2, D: 3, E: 4, F: 5, G: 6, K: 7, M: 8, L: 9);

impl Bundle for () {}
