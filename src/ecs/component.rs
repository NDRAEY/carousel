use std::any::TypeId;

/// Defines function used to properly drop type-erased raw value.
type DropFn = unsafe fn(*mut u8);

/// Stores type information and a raw pointer to an ECS component.
#[derive(Debug)]
pub struct RawComponent {
    /// Type of component.
    type_id: TypeId,

    /// Raw pointer to raw representation of a component.
    raw: *mut u8,

    /// Drop function used for proper type-erased drop.
    drop_fn: DropFn,
}

/// Raw component implementation.
impl RawComponent {
    /// Creates new raw component.
    pub(crate) fn new<T: 'static>(data: T) -> Self {
        Self {
            type_id: TypeId::of::<T>(),
            raw: Box::into_raw(Box::new(data)) as *mut u8,
            drop_fn: Self::make_drop_fn::<T>(),
        }
    }

    /// Makes drop function for specified type.
    fn make_drop_fn<T>() -> DropFn {
        // A function template
        fn shim<T>(data: *mut u8) {
            drop(unsafe { Box::from_raw(data as *mut T) })
        }
        shim::<T>
    }

    /// Casts the stored component to an immutable reference of type T.
    ///
    /// Returns Some if the stored component has type T, or None
    /// if the type identifiers do not match.
    ///
    /// # Safety
    /// The caller must ensure that self.raw points to a valid instance
    /// of the component type represented by self.type_id.
    ///
    pub(crate) unsafe fn cast<'a, T: 'static>(&'a self) -> Option<&'a T> {
        if self.type_id == TypeId::of::<T>() {
            unsafe { Some(&*(self.raw as *mut T)) }
        } else {
            None
        }
    }

    /// Casts the stored component to an mutable reference of type T.
    ///
    /// Returns Some if the stored component has type T, or None
    /// if the type identifiers do not match.
    ///
    /// # Safety
    /// The caller must ensure that self.raw points to a valid instance
    /// of the component type represented by self.type_id.
    ///
    pub(crate) unsafe fn cast_mut<'a, T: 'static>(&'a mut self) -> Option<&'a mut T> {
        if self.type_id == TypeId::of::<T>() {
            unsafe { Some(&mut *(self.raw as *mut T)) }
        } else {
            None
        }
    }

    /// Returns whether the stored component has the specified type ID.
    pub fn has_type_id(&self, id: TypeId) -> bool {
        self.type_id == id
    }

    /// Returns whether the stored component has the type.
    pub fn has_type<T: 'static>(&self) -> bool {
        self.type_id == TypeId::of::<T>()
    }

    /// Returns a raw pointer to the stored component data.
    ///
    /// # Safety
    /// The returned pointer is only valid while the underlying component
    /// remains alive and at its current location.
    ///
    pub unsafe fn raw_ptr(&self) -> *mut u8 {
        self.raw
    }
}

/// Drop implementation
impl Drop for RawComponent {
    fn drop(&mut self) {
        unsafe {
            (self.drop_fn)(self.raw);
        }
    }
}

/// Tests for raw component
#[cfg(test)]
#[allow(unsafe_op_in_unsafe_fn)]
mod tests {
    use std::any::TypeId;

    use crate::ecs::component::RawComponent;

    #[test]
    fn test_cast() {
        let component = RawComponent::new(123);
        let data = unsafe { component.cast::<i32>().unwrap() };
        assert_eq!(*data, 123)
    }

    #[test]
    fn test_cast_1() {
        let component = RawComponent::new(123);
        let data = unsafe { component.cast::<bool>() };
        assert_eq!(data, None)
    }

    #[test]
    fn test_type_id() {
        let component = RawComponent::new(123);
        assert_eq!(component.type_id, TypeId::of::<i32>())
    }

    #[test]
    fn test_has_type() {
        let component = RawComponent::new(123);
        assert!(component.has_type::<i32>())
    }

    #[test]
    fn test_has_type_id() {
        let component = RawComponent::new(123);
        assert!(component.has_type_id(TypeId::of::<i32>()))
    }

    #[test]
    fn test_raw_ptr() {
        let component = RawComponent::new(123);
        let ptr = unsafe { component.raw_ptr() };
        assert_eq!(ptr, component.raw)
    }
}
