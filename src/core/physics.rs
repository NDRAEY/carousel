use crate::{
    core::settings::PhysicsSettings,
    ecs::{World, entity::EntityId},
    stage::{
        basic::{Position, Rotation},
        physics::{BodyKind, BodyShape},
    },
};
use rapier2d::{
    dynamics::{RigidBody, RigidBodyBuilder, RigidBodyHandle},
    geometry::{Collider, ColliderBuilder, ColliderHandle},
    math::{Pose2, Vec2},
    pipeline::PhysicsWorld,
};
use std::collections::HashMap;

/// Defines a synced pose for world from physics world
#[derive(Clone, Copy, PartialEq)]
struct Synced {
    x: i32,
    y: i32,
    deg: f32,
}

/// Defines a body handles
#[allow(unused)]
struct BodyHandles {
    rb: RigidBodyHandle,
    col: ColliderHandle,

    /// Last synchronized position
    synced: Synced,
}

/// Defines a single command for physics step context
#[derive(Clone, Debug)]
pub enum PhysicsCommand {
    /// Registers a body
    Body {
        id: EntityId,
        kind: BodyKind,
        is_sensor: bool,
        shape: BodyShape,
        restitution: f32,
        density: f32,
    },

    /// Performs a physics step
    Step,
}

/// Defines a physics context that manages the stage's physics
pub struct PhysicsCtxt {
    /// A rapier's physics world
    world: PhysicsWorld,

    /// Physics body handles map
    handles: HashMap<EntityId, BodyHandles>,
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
            handles: HashMap::new(),
        }
    }

    /// Performs physics step
    fn step(&mut self) {
        self.world.step();
    }

    /// Inserts a body
    fn insert(&mut self, id: EntityId, body: (RigidBody, Collider), pose: Synced) {
        // If body is not already registered
        if !self.handles.contains_key(&id) {
            let handles = self.world.insert(body.0, body.1);
            self.handles.insert(
                id,
                BodyHandles {
                    rb: handles.0,
                    col: handles.1,
                    synced: pose,
                },
            );
        }
    }

    /// Applies force to a body
    pub fn apply_force(&mut self, id: EntityId, force: (i32, i32)) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.add_force(Vec2::new(force.0 as f32, force.1 as f32), true);
    }

    /// Applies impulse to a body
    pub fn apply_impulse(&mut self, id: EntityId, impulse: (i32, i32)) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.apply_impulse(Vec2::new(impulse.0 as f32, impulse.1 as f32), true);
    }

    /// Sets velocity of a body
    pub fn set_velocity(&mut self, id: EntityId, vel: (f32, f32)) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.set_linvel(Vec2::new(vel.0, vel.1), true);
    }

    /// Sets angular velocity of a body
    pub fn set_angular_velocity(&mut self, id: EntityId, vel: f32) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.set_angvel(vel, true);
    }

    /// Returns velocity of a body
    pub fn get_velocity(&mut self, id: EntityId) -> (f32, f32) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        let vel = rb.linvel();
        (vel.x, vel.y)
    }

    /// Returns angular velocity of a body
    pub fn get_angular_velocity(&mut self, id: EntityId) -> f32 {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.angvel()
    }

    /// Returns whether there is a collision between physical bodies
    pub fn collides(&mut self, a: EntityId, b: EntityId) -> bool {
        let a = self
            .handles
            .get(&a)
            .expect(&format!("entity with id `{}` is not a physics body", a.0));
        let b = self
            .handles
            .get(&b)
            .expect(&format!("entity with id `{}` is not a physics body", b.0));

        if let Some(contact) = self.world.narrow_phase.contact_pair(a.col, b.col) {
            contact.has_any_active_contact()
        } else {
            false
        }
    }
}

/// Defines a single physics step context
pub struct PhysicsStepCtxt<'ctxt> {
    /// An ECS world reference
    world: &'ctxt mut World,

    /// Physics context reference
    ctxt: &'ctxt mut PhysicsCtxt,
}

/// Physics step context implementation
impl<'ctxt> PhysicsStepCtxt<'ctxt> {
    /// Creates new physics step context
    pub fn new(world: &'ctxt mut World, ctxt: &'ctxt mut PhysicsCtxt) -> Self {
        Self { world, ctxt }
    }

    /// Returns position of an entity
    ///
    /// # Panics
    /// Panics if component doesn't exist
    ///
    fn position_of(&mut self, id: EntityId) -> &Position {
        self.world
            .get::<Position>(id)
            .expect("no position component on physics body")
    }

    /// Returns rotation of an entity
    ///
    /// # Panics
    /// Panics if component doesn't exist
    ///
    fn rotation_of(&mut self, id: EntityId) -> &Rotation {
        self.world
            .get::<Rotation>(id)
            .expect("no rotation component on physics body")
    }

    /// Converts shape to collider builder
    fn shape_to_collider_builder(shape: BodyShape) -> ColliderBuilder {
        match shape {
            BodyShape::Ball(r) => ColliderBuilder::ball(r),
            BodyShape::Cuboid(w, h) => ColliderBuilder::cuboid(w / 2.0, h / 2.0),
            BodyShape::Capsule(h, r) => ColliderBuilder::capsule_y(h / 2.0, r),
        }
    }

    /// Registers an entity body
    fn register_body(
        &mut self,
        id: EntityId,
        kind: BodyKind,
        is_sensor: bool,
        shape: BodyShape,
        restitution: f32,
        density: f32,
    ) {
        // Getting position and rotation components
        let position = self.position_of(id).clone();
        let rotation = self.rotation_of(id).clone();

        // Calculating rapier's pose
        let pose = Pose2::new(
            Vec2::new(position.0 as f32, position.1 as f32),
            rotation.0.to_radians(),
        );

        // Preparing collider builder
        let collider_builder = Self::shape_to_collider_builder(shape);

        // Registering body
        self.ctxt.insert(
            id,
            (
                match kind {
                    BodyKind::Dynamic => RigidBodyBuilder::dynamic(),
                    BodyKind::Fixed => RigidBodyBuilder::fixed(),
                    BodyKind::Kinematic => RigidBodyBuilder::kinematic_position_based(),
                }
                .pose(pose)
                .build(),
                collider_builder
                    .restitution(restitution)
                    .density(density)
                    .sensor(is_sensor)
                    .build(),
            ),
            Synced {
                x: position.0,
                y: position.1,
                deg: rotation.0,
            },
        );
    }

    /// Synchronizes ECS poses to a physics ones
    fn sync_to_physics(&mut self) {
        // Deconstructing fields borrow to not clone handles
        let Self { world, ctxt } = self;

        // Iterating over handles for sync
        for (id, handles) in ctxt.handles.iter_mut() {
            // Getting entity position and rotation
            let (position, rotation) = (
                world
                    .get::<Position>(*id)
                    .expect("no position component on physics body"),
                world
                    .get::<Rotation>(*id)
                    .expect("no rotation component on physics body"),
            );

            // Preparing new synced
            let now = Synced {
                x: position.0,
                y: position.1,
                deg: rotation.0,
            };

            // Checking for changes in poses
            if now == handles.synced {
                continue;
            }

            // Performing synchronization
            let rb = &mut ctxt.world.bodies[handles.rb];
            rb.set_position(
                Pose2::new(Vec2::new(now.x as f32, now.y as f32), now.deg.to_radians()),
                true, // Waking up body
            );

            // Zeroing out linear and angular velocity
            rb.set_linvel(Vec2::ZERO, false);
            rb.set_angvel(0.0, false);

            // Updating sync info
            handles.synced = now;
        }
    }

    /// Synchronizes physics poses to a ECS ones
    fn sync_from_physics(&mut self) {
        // Deconstructing fields borrow to not clone handles
        let Self { world, ctxt } = self;

        // Iterating over handles for sync
        for (id, handles) in ctxt.handles.iter_mut() {
            // Skipping sleeping and fixed bodies
            let body = &ctxt.world.bodies[handles.rb];
            if body.is_fixed() || body.is_sleeping() {
                continue;
            }

            // Getting entity pose
            let pose = body.position();

            // Preparing new synced
            let now = Synced {
                x: pose.translation.x as i32,
                y: pose.translation.y as i32,
                deg: pose.rotation.angle().to_degrees(),
            };

            // Checking for changes in poses
            if now == handles.synced {
                continue;
            }

            // Performing synchronization
            let position = world
                .get_mut::<Position>(*id)
                .expect("no position component on physics body");
            position.0 = now.x;
            position.1 = now.y;

            let rotation = world
                .get_mut::<Rotation>(*id)
                .expect("no rotation component on physics body");
            rotation.0 = now.deg;

            // Updating sync info
            handles.synced = now;
        }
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
