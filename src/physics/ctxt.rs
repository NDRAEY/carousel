use crate::{
    core::settings::PhysicsSettings,
    ecs::{World, entity::EntityId},
    physics::{
        PhysicsCommand,
        sync::{BodyHandles, BodySnapshot},
    },
    stage::basic::{Position, Rotation},
    util::{AHashMap, NoHashMap},
};
use nohash_hasher::BuildNoHashHasher;
use rapier2d::{
    dynamics::RigidBody,
    geometry::{Collider, ColliderHandle},
    pipeline::PhysicsWorld,
};
use std::collections::HashMap;

/// Defines a physics context that manages the stage's physics
pub struct PhysicsCtxt {
    /// A rapier's physics world
    pub world: PhysicsWorld,

    /// Physics body handles map
    pub(super) handles: NoHashMap<EntityId, BodyHandles>,

    /// Collider handle to entity map
    pub(super) collider_to_entity: AHashMap<ColliderHandle, EntityId>,
}

/// Physics context implementation
impl PhysicsCtxt {
    /// Creates a new physics context
    pub fn new(settings: PhysicsSettings) -> Self {
        let mut world = PhysicsWorld::new();
        world.integration_parameters.dt = settings.dt;
        world.gravity = settings.gravity.into();

        Self {
            world,
            handles: HashMap::with_hasher(BuildNoHashHasher::new()),
            collider_to_entity: HashMap::with_hasher(ahash::RandomState::new()),
        }
    }

    /// Performs a `rapier2d` physics step
    fn step(&mut self) {
        self.world.step();
    }

    /// Inserts a body to a world and handles maps if not already exists
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub(super) fn insert(
        &mut self,
        id: EntityId,
        body: (RigidBody, Collider),
        snapshot: BodySnapshot,
    ) {
        // If body is not already registered
        if !self.handles.contains_key(&id) {
            let handles = self.world.insert(body.0, body.1);
            self.handles.insert(
                id,
                BodyHandles {
                    rb: handles.0,
                    col: handles.1,
                    snapshot,
                },
            );
            self.collider_to_entity.insert(handles.1, id);
        }
    }
}

/// Defines a single physics sync context
pub struct PhysicsSyncCtxt<'ctxt> {
    /// An ECS world reference
    pub(super) world: &'ctxt mut World,

    /// Physics context reference
    pub(super) ctxt: &'ctxt mut PhysicsCtxt,
}

/// Physics step context implementation
impl<'ctxt> PhysicsSyncCtxt<'ctxt> {
    /// Creates new physics step context
    pub fn new(world: &'ctxt mut World, ctxt: &'ctxt mut PhysicsCtxt) -> Self {
        Self { world, ctxt }
    }

    /// Returns position of an entity
    ///
    /// # Panics
    /// Panics if component doesn't exist
    ///
    pub(super) fn position_of(&mut self, id: EntityId) -> &Position {
        self.world
            .get::<Position>(id)
            .expect("no position component on physics body")
    }

    /// Returns rotation of an entity
    ///
    /// # Panics
    /// Panics if component doesn't exist
    ///
    pub(super) fn rotation_of(&mut self, id: EntityId) -> &Rotation {
        self.world
            .get::<Rotation>(id)
            .expect("no rotation component on physics body")
    }

    /// Performs physics step
    fn step(&mut self) {
        // 0. Syncing physics poses with world ones
        self.sync_to_physics();

        // 1. Performing physics step
        self.ctxt.step();

        // 2. Syncing world poses with physics ones
        self.sync_from_physics();
    }

    /// Performs a single command
    fn perform_command(&mut self, command: PhysicsCommand) {
        match command {
            PhysicsCommand::Body {
                id,
                kind,
                is_sensor,
                shape,
                restitution,
                density,
            } => self.register_body(id, kind, is_sensor, shape, restitution, density),
            PhysicsCommand::Step => self.step(),
        }
    }

    /// Performs all the passed physics commands
    pub fn perform(&mut self, queue: Vec<PhysicsCommand>) {
        for command in queue {
            self.perform_command(command)
        }
    }
}
