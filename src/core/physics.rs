use crate::{
    core::settings::PhysicsSettings,
    ecs::{World, entity::EntityId},
    stage::{
        basic::{Position, Rotation},
        physics::BodyShape,
    },
};
use rapier2d::{
    dynamics::{RigidBody, RigidBodyBuilder, RigidBodyHandle},
    geometry::{Collider, ColliderBuilder, ColliderHandle, Shape},
    math::{Pose2, Vec2},
    pipeline::PhysicsWorld,
};
use std::collections::HashMap;

/// Defines a single command for physics step context
#[derive(Clone, Debug)]
pub enum PhysicsCommand {
    /// Registers a body
    Body {
        id: EntityId,
        is_fixed: bool,
        shape: BodyShape,
        restitution: f32,
    },

    /// Performs a physics step
    Step,
}

/// Defines a physics context that manages the stage's physics
pub struct PhysicsCtxt {
    /// A rapier's physics world
    world: PhysicsWorld,

    /// Physics body handles map
    handles: HashMap<EntityId, (RigidBodyHandle, ColliderHandle)>,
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
    fn insert(&mut self, id: EntityId, body: (RigidBody, Collider)) {
        // If body is not already registered
        if !self.handles.contains_key(&id) {
            let handles = self.world.insert(body.0, body.1);
            self.handles.insert(id, handles);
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

    /// Returns position of an entity
    ///
    /// # Panics
    /// Panics if component doesn't exist
    ///
    fn mut_position_of(&mut self, id: EntityId) -> &mut Position {
        self.world
            .get_mut::<Position>(id)
            .expect("no position component on physics body")
    }

    /// Returns rotation of an entity
    ///
    /// # Panics
    /// Panics if component doesn't exist
    ///
    fn mut_rotation_of(&mut self, id: EntityId) -> &mut Rotation {
        self.world
            .get_mut::<Rotation>(id)
            .expect("no rotation component on physics body")
    }

    /// Calculates half width and height of body shape
    /// Rreturs same width and height for ball
    fn body_shape_halfs(shape: BodyShape) -> (f32, f32) {
        match shape {
            BodyShape::Ball(r) => (r, r),
            BodyShape::Cuboid(w, h) => (w / 2.0, h / 2.0),
        }
    }

    /// Calculates rapier pose 2d from body shape, position and rotation
    fn calculate_rapier_pose2(shape: BodyShape, position: Position, rotation: Rotation) -> Pose2 {
        // Calculating half width and height for cuboid
        // and returning same width and height for ball
        let (half_width, half_height) = Self::body_shape_halfs(shape);

        // Calculating pose
        Pose2::new(
            Vec2::new(
                position.0 as f32 + half_width,
                position.1 as f32 + half_height,
            ),
            rotation.0,
        )
    }

    /// Converts shape to collider builder
    fn shape_to_collider_builder(shape: BodyShape) -> ColliderBuilder {
        match shape {
            BodyShape::Ball(r) => ColliderBuilder::ball(r),
            BodyShape::Cuboid(w, h) => ColliderBuilder::cuboid(w / 2.0, h / 2.0),
        }
        .contact_skin(0.05)
    }

    /// Registers an entity body
    fn register_body(&mut self, id: EntityId, is_fixed: bool, shape: BodyShape, restitution: f32) {
        // Getting position and rotation components
        let position = self.position_of(id).clone();
        let rotation = self.rotation_of(id).clone();

        // Calculating rapier's pose
        let pose = Self::calculate_rapier_pose2(shape, position, rotation);

        // Preparing collider builder
        let collider_builder = Self::shape_to_collider_builder(shape);

        // Registering body
        self.ctxt.insert(
            id,
            (
                if is_fixed {
                    RigidBodyBuilder::fixed()
                } else {
                    RigidBodyBuilder::dynamic()
                }
                .pose(pose)
                .build(),
                collider_builder.restitution(restitution).build(),
            ),
        );
    }

    /// Calculates half width and height of collider shape
    fn collider_shape_halfs(shape: &dyn Shape) -> (f32, f32) {
        if let Some(cuboid) = shape.as_cuboid() {
            (cuboid.half_extents.x, cuboid.half_extents.y)
        } else {
            let ball = shape.as_ball().unwrap();
            (ball.radius / 2.0, ball.radius / 2.0)
        }
    }

    /// Performs physics step and returns new entity's positions
    fn step(&mut self) {
        // 0. Performing physics step
        self.ctxt.step();

        // 1. Updating entity poses
        for (id, (rb, col)) in self.ctxt.handles.clone() {
            // Getting rigid body and collider
            let rb = &self.ctxt.world.bodies[rb];
            let col = &self.ctxt.world.colliders[col];

            // Getting rigid body pose
            let pose = *rb.position();

            // Calculating half width and height
            let (half_width, half_height) = Self::collider_shape_halfs(col.shape());

            // 1.0 Updating entity position
            let position = self.mut_position_of(id);
            position.0 = (pose.translation.x - half_width).round() as i32;
            position.1 = (pose.translation.y - half_height).round() as i32;

            // 1.1 Updating entity position
            let rotation = self.mut_rotation_of(id);
            rotation.0 = pose.rotation.angle().to_degrees();
        }
    }

    /// Performs a single command
    fn perform_command(&mut self, command: PhysicsCommand) {
        match command {
            PhysicsCommand::Body {
                id,
                is_fixed,
                shape,
                restitution,
            } => self.register_body(id, is_fixed, shape, restitution),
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
