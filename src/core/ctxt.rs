use crate::{core::settings::WindowSettings, ecs::World};
use raylib::{RaylibHandle, RaylibThread, drawing::RaylibDrawHandle};

/// Defines a raylib context that contains
/// all necessary information to communicate with raylib
pub struct RaylibCtxt {
    /// A handle used to communicate with raylib
    pub(crate) handle: RaylibHandle,

    /// A thread of raylib
    pub(crate) thread: RaylibThread,
}

/// Raylib context implementation
impl RaylibCtxt {
    /// Creates new raylib context
    pub(crate) fn new(settings: WindowSettings) -> Self {
        let (handle, thread) = raylib::init()
            .title(settings.title)
            .width(settings.width as i32)
            .height(settings.height as i32)
            .build();
        Self { handle, thread }
    }

    /// Begins drawing process
    pub fn draw(&mut self) -> RaylibDrawHandle<'_> {
        self.handle.begin_drawing(&self.thread)
    }
}

/// Defines an engine context that is passed
/// to user program to communicate with an engine
pub struct Ctxt {
    /// An `ECS` world
    pub world: World,

    /// A raylib context
    pub raylib: RaylibCtxt,
}

/// Engine context implementation
impl Ctxt {
    /// Creates a new context
    pub(crate) fn new(raylib: RaylibCtxt) -> Self {
        Self {
            world: World::new(),
            raylib,
        }
    }
}
