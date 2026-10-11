use crate::{
    core::settings::PhysicsSettings,
    ecs::{World, entity::EntityId},
    stage::{
        basic::{Position, Rotation},
        physics::{Body, BodyKind, BodyShape},
    },
};
use rapier2d::{
    dynamics::{RigidBody, RigidBodyBuilder, RigidBodyHandle, RigidBodyType},
    geometry::{Collider, ColliderBuilder, ColliderHandle, ContactPair},
    math::{Pose2, Vec2},
    pipeline::PhysicsWorld,
};
use std::collections::HashMap;

/// Defines a synced pose for world from physics world
#[derive(Clone, Copy, PartialEq)]
struct SyncedPose {
    x: i32,
    y: i32,
    deg: f32,
}

/// Defines a synced body for world from physics world
#[derive(Clone, Copy, PartialEq)]
struct SyncedBody {
    kind: BodyKind,
    is_sensor: bool,
    restitution: f32,
    density: f32,
}

/// Defines a body handles
#[allow(unused)]
struct BodyHandles {
    rb: RigidBodyHandle,
    col: ColliderHandle,

    /// Last synchronized pose
    synced_pose: SyncedPose,

    /// Last synchronized body
    synced_body: SyncedBody,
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

    /// Collider handle to entity map
    collider_to_entity: HashMap<ColliderHandle, EntityId>,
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
            collider_to_entity: HashMap::new(),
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
    fn insert(
        &mut self,
        id: EntityId,
        body: (RigidBody, Collider),
        synced_pose: SyncedPose,
        synced_body: SyncedBody,
    ) {
        // If body is not already registered
        if !self.handles.contains_key(&id) {
            let handles = self.world.insert(body.0, body.1);
            self.handles.insert(
                id,
                BodyHandles {
                    rb: handles.0,
                    col: handles.1,
                    synced_pose,
                    synced_body,
                },
            );
            self.collider_to_entity.insert(handles.1, id);
        }
    }

    /// Applies a continuous force to this body (like thrust, wind, or magnets).
    /// Unlike apply_impulse() which is instant, a force is applied continuously over time.
    /// Successive calls to add_force() accumulate.
    ///
    /// # Use for:
    /// - Rocket/jet thrust
    /// - Wind or water currents
    /// - Magnetic/gravity fields
    /// - Continuous pushing/pulling
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn add_force(&mut self, id: EntityId, force: (f32, f32)) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.add_force(Vec2::new(force.0, force.1), true);
    }

    /// Applies force at a specific point on the body (creates both force and torque).
    ///
    /// When you push an object off-center, it both moves AND spins. This method handles both effects.
    /// The force creates linear acceleration, and the offset from center-of-mass creates torque.
    ///
    /// # Use for:
    /// - Forces applied at contact points
    /// - Explosions at specific locations
    /// - Pushing objects.
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn add_force_at(&mut self, id: EntityId, point: (f32, f32), force: (f32, f32)) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.add_force_at_point(
            Vec2::new(force.0, force.1),
            Vec2::new(point.0, point.1),
            true,
        );
    }

    /// Instantly changes the velocity by applying an impulse (like a kick or explosion).
    /// An impulse is an instant change in momentum.
    /// Think of it as a “one-time push” that immediately affects velocity.
    ///
    /// # Use for:
    /// - Jumping (apply upward impulse)
    /// - Explosions pushing objects away
    /// - Getting hit by something
    /// - Launching projectiles
    ///
    /// The effect depends on the body’s mass - heavier objects will be affected less by the same impulse.
    /// For continuous forces (like rocket thrust or wind), use `add_force()` instead.
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn apply_impulse(&mut self, id: EntityId, impulse: (f32, f32)) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.apply_impulse(Vec2::new(impulse.0, impulse.1), true);
    }

    /// Applies impulse at a specific point on the body
    /// (creates both linear and angular effects).
    /// Like add_force_at_point() but instant instead of continuous.
    ///
    /// When you hit an object off-center,
    /// it both flies away AND spins - this method handles both.
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn apply_impulse_at(&mut self, id: EntityId, point: (f32, f32), impulse: (f32, f32)) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.apply_impulse_at_point(
            Vec2::new(impulse.0, impulse.1),
            Vec2::new(point.0, point.1),
            true,
        );
    }

    /// Applies a continuous rotational force (torque) to spin this body.
    /// Like `add_force()` but for rotation. Successive calls accumulate, and the torque
    /// is not cleared automatically (see reset_torques()).
    ///
    /// positive = counter-clockwise, negative = clockwise.
    /// Only affects dynamic bodies.
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn add_torque(&mut self, id: EntityId, torque: f32) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.add_torque(torque, true);
    }

    /// Applies an angular impulse at the center-of-mass of this rigid-body.
    /// The impulse is applied right away, changing the angular velocity.
    /// This does nothing on non-dynamic bodies.
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn apply_torque_impulse(&mut self, id: EntityId, torque: f32) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.apply_torque_impulse(torque, true);
    }

    /// Sets how fast this body is moving (linear velocity).
    /// This directly sets the body’s velocity without applying forces.
    ///
    /// # Use for:
    /// - Player character movement
    /// - Kinematic object control
    /// - Ping pong ball
    /// - Instantly changing an object’s speed
    ///
    /// For physics-based movement, consider using `apply_impulse()` or `add_force()`
    /// instead for more realistic behavior.
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn set_velocity(&mut self, id: EntityId, vel: (f32, f32)) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.set_linvel(Vec2::new(vel.0, vel.1), true);
    }

    /// Sets angular velocity of a body in radians.
    /// Physics body will be woken up if it was put to sleep because it did not move for a while.
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn set_angular_velocity(&mut self, id: EntityId, vel: f32) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.set_angvel(vel, true);
    }

    /// Returns current linear velocity (speed and direction of movement).
    /// This is how fast the body is moving in units per second.
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn get_velocity(&mut self, id: EntityId) -> (f32, f32) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        let vel = rb.linvel();
        (vel.x, vel.y)
    }

    /// Returns angular velocity of a body in radians
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn get_angular_velocity(&mut self, id: EntityId) -> f32 {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.angvel()
    }

    /// Teleports this body to a new position and rotation (in radians) (ignoring physics).
    ///
    /// ⚠️ Warning: Instantly moves the body without checking for collisions!
    /// For position-based kinematic bodies, this also resets their interpolated velocity to zero.
    /// Use for respawning, level transitions, or resetting positions.
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn set_position(&mut self, id: EntityId, pos: (f32, f32), rot: f32) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.set_position(Pose2::new(Vec2::new(pos.0, pos.1), rot), true);
    }

    /// Teleports this body to a new position and rotation (ignoring physics).
    ///
    /// ⚠️ Warning: Instantly moves the body without checking for collisions!
    /// For position-based kinematic bodies, this also resets their interpolated velocity to zero.
    /// Use for respawning, level transitions, or resetting positions.
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn set_pose(&mut self, id: EntityId, pose: Pose2) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.set_position(pose, true);
    }

    /// The current position (translation + rotation) of this physics body in world space.
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn get_position(&mut self, id: EntityId) -> Pose2 {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        *rb.position()
    }

    /// Returns whether there is a intersection between physical bodies
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn intersects(&mut self, a: EntityId, b: EntityId) -> bool {
        let a = self
            .handles
            .get(&a)
            .unwrap_or_else(|| panic!("entity with id `{}` is not a physics body", a.0));
        let b = self
            .handles
            .get(&b)
            .unwrap_or_else(|| panic!("entity with id `{}` is not a physics body", b.0));

        self.world.narrow_phase.intersection_pair(a.col, b.col) == Some(true)
    }

    /// Returns whether there is a collision between physical bodies
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn collides(&mut self, a: EntityId, b: EntityId) -> bool {
        let a = self
            .handles
            .get(&a)
            .unwrap_or_else(|| panic!("entity with id `{}` is not a physics body", a.0));
        let b = self
            .handles
            .get(&b)
            .unwrap_or_else(|| panic!("entity with id `{}` is not a physics body", b.0));

        self.world
            .narrow_phase
            .contact_pair(a.col, b.col)
            .map_or(false, |c| c.has_any_active_contact())
    }

    /// Returns a contact pair between physical bodies
    ///
    /// If this returns None, there is no contact between the two colliders.
    /// If this returns Some, then there may be a contact between the two colliders.
    /// Check the result `ContactPair::has_any_active_contact`
    /// method to see if there is an actual contact.
    ///
    /// # Panics
    /// Panics if one or more entities are not a physics bodies
    ///
    pub fn contact_pair(&mut self, a: EntityId, b: EntityId) -> Option<ContactPair> {
        let a = self
            .handles
            .get(&a)
            .expect(&format!("entity with id `{}` is not a physics body", a.0));
        let b = self
            .handles
            .get(&b)
            .expect(&format!("entity with id `{}` is not a physics body", b.0));

        self.world.narrow_phase.contact_pair(a.col, b.col).cloned()
    }

    /// Returns all of the entities specified one intersects with
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn intersections(&mut self, id: EntityId) -> Vec<EntityId> {
        let handle = self
            .handles
            .get(&id)
            .expect(&format!("entity with id `{}` is not a physics body", id.0));

        let mut result = Vec::new();
        for pair in self.world.narrow_phase.intersection_pairs_with(handle.col) {
            if pair.2 {
                let handle = if pair.0 == handle.col { pair.1 } else { pair.0 };
                if let Some(entity) = self.collider_to_entity.get(&handle) {
                    result.push(*entity)
                }
            }
        }

        result
    }

    /// Returns all of the entities specified one collides with
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn collisions(&mut self, id: EntityId) -> Vec<EntityId> {
        let handle = self
            .handles
            .get(&id)
            .expect(&format!("entity with id `{}` is not a physics body", id.0));

        let mut result = Vec::new();
        for pair in self.world.narrow_phase.contact_pairs_with(handle.col) {
            let handle = if pair.collider1 == handle.col {
                pair.collider2
            } else {
                pair.collider1
            };
            if let Some(entity) = self.collider_to_entity.get(&handle) {
                result.push(*entity)
            }
        }

        result
    }

    /// Locks entity rotations
    ///
    /// When locked, the body cannot rotate at all (useful for keeping objects upright).
    /// Use for characters that shouldn’t tip over, or objects that should only slide.
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn lock_rotations(&mut self, id: EntityId) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.lock_rotations(true, true);
    }

    /// Unlocks entity rotations
    ///
    /// When locked, the body cannot rotate at all (useful for keeping objects upright).
    /// Use for characters that shouldn’t tip over, or objects that should only slide.
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn unlock_rotations(&mut self, id: EntityId) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.lock_rotations(false, true);
    }

    /// Toggles entity rotations lock
    ///
    /// When locked, the body cannot rotate at all (useful for keeping objects upright).
    /// Use for characters that shouldn’t tip over, or objects that should only slide.
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn toggle_rotations(&mut self, id: EntityId) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.lock_rotations(!rb.is_rotation_locked(), true);
    }

    /// Returns whether entity rotations are locked
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn is_rotations_locked(&mut self, id: EntityId) -> bool {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.is_rotation_locked()
    }

    /// Forces a physics body to sleep immediately (stop simulating it).
    ///
    /// Sleeping bodies are excluded from physics simulation until disturbed.
    /// Use to manually deactivate bodies you know won’t move for a while.
    ///
    /// The body will auto-wake if:
    /// = Hit by a moving object
    /// - Connected via joint to a moving body
    /// - Manually woken with `wake_up()`
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn sleep(&mut self, id: EntityId) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.sleep();
    }

    /// Wakes up a physics body body if it’s sleeping,
    /// making it active in the simulation.
    ///
    /// # Parameters
    /// `strong` - If true, guarantees the body stays awake for multiple frames.
    /// If false, it might sleep again immediately if conditions are met.
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn wake_up(&mut self, id: EntityId, strong: bool) {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.wake_up(strong);
    }

    /// Returns whether physics body is sleeping
    ///
    /// # Panics
    /// Panics if entity is not a physics body
    ///
    pub fn is_sleeping(&mut self, id: EntityId) -> bool {
        let handles = self
            .handles
            .get(&id)
            .expect(&format!("entity `{}` is not a physics body", id.0));
        let rb = &mut self.world.bodies[handles.rb];
        rb.is_sleeping()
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
            BodyShape::Poly { vertices, indices } => ColliderBuilder::polyline(vertices, indices),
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
            SyncedPose {
                x: position.0,
                y: position.1,
                deg: rotation.0,
            },
            SyncedBody {
                kind,
                is_sensor,
                restitution,
                density,
            },
        );
    }

    /// Converts body kind to body type
    fn kind_to_body_type(kind: BodyKind) -> RigidBodyType {
        match kind {
            BodyKind::Dynamic => RigidBodyType::Dynamic,
            BodyKind::Fixed => RigidBodyType::Fixed,
            BodyKind::Kinematic => RigidBodyType::KinematicPositionBased,
        }
    }

    /// Synchronizes ECS poses to a physics ones
    ///
    /// # Panics
    /// Panics if no position or rotation component on physics body
    ///
    fn sync_to_physics(&mut self) {
        // Deconstructing fields borrow to not clone handles
        let Self { world, ctxt } = self;

        // Iterating over handles for sync
        let mut for_removal = Vec::new();
        for (id, handles) in ctxt.handles.iter_mut() {
            // Getting entity body, position and rotation
            let Some(body) = world.get::<Body>(*id) else {
                for_removal.push(*id);
                continue;
            };
            let (position, rotation) = (
                world
                    .get::<Position>(*id)
                    .expect("no position component on physics body"),
                world
                    .get::<Rotation>(*id)
                    .expect("no rotation component on physics body"),
            );

            // Preparing new synced
            let now = (
                SyncedPose {
                    x: position.0,
                    y: position.1,
                    deg: rotation.0,
                },
                SyncedBody {
                    kind: body.kind,
                    is_sensor: body.is_sensor,
                    restitution: body.restitution,
                    density: body.density,
                },
            );

            // Checking for changes in poses
            if now == (handles.synced_pose, handles.synced_body) {
                continue;
            }

            // Performing synchronization
            let rb = &mut ctxt.world.bodies[handles.rb];
            rb.set_position(
                Pose2::new(
                    Vec2::new(now.0.x as f32, now.0.y as f32),
                    now.0.deg.to_radians(),
                ),
                true, // Waking up body
            );
            let col = &mut ctxt.world.colliders[handles.col];
            col.set_restitution(now.1.restitution);
            col.set_density(now.1.density);
            col.set_sensor(now.1.is_sensor);

            // Zeroing out linear and angular velocity
            rb.set_linvel(Vec2::ZERO, true);
            rb.set_angvel(0.0, true);
            rb.set_body_type(Self::kind_to_body_type(now.1.kind), true);

            // Updating sync info
            handles.synced_pose = now.0;
            handles.synced_body = now.1;
        }

        // Removing entities marked for removal
        for entity in for_removal {
            if let Some(h) = self.ctxt.handles.remove(&entity) {
                self.ctxt.collider_to_entity.remove(&h.col);
                self.ctxt.world.remove_body(h.rb);
            }
        }
    }

    /// Converts body type to body kind
    fn type_to_body_kind(kind: RigidBodyType) -> BodyKind {
        match kind {
            RigidBodyType::Dynamic => BodyKind::Dynamic,
            RigidBodyType::Fixed => BodyKind::Fixed,
            RigidBodyType::KinematicPositionBased => BodyKind::Kinematic,
            other => panic!("`{other:?}` body type is not supported"),
        }
    }

    /// Synchronizes physics poses to a ECS ones
    ///
    /// # Panics
    /// Panics if no position or rotation component on physics body
    ///
    fn sync_from_physics(&mut self) {
        // Deconstructing fields borrow to not clone handles
        let Self { world, ctxt } = self;

        // Iterating over handles for sync
        for (id, handles) in ctxt.handles.iter_mut() {
            // Skipping sleeping and fixed bodies
            let body = &ctxt.world.bodies[handles.rb];
            let col = &ctxt.world.colliders[handles.col];
            if body.is_fixed() || body.is_sleeping() {
                continue;
            }

            // Getting entity pose
            let pose = body.position();

            // Preparing new synced
            let now = (
                SyncedPose {
                    x: pose.translation.x as i32,
                    y: pose.translation.y as i32,
                    deg: pose.rotation.angle().to_degrees(),
                },
                SyncedBody {
                    kind: Self::type_to_body_kind(body.body_type()),
                    is_sensor: col.is_sensor(),
                    restitution: col.restitution(),
                    density: col.density(),
                },
            );

            // Checking for changes in poses
            if now == (handles.synced_pose, handles.synced_body) {
                continue;
            }

            // Performing pose synchronization
            let position = world
                .get_mut::<Position>(*id)
                .expect("no position component on physics body");
            position.0 = now.0.x;
            position.1 = now.0.y;
            let rotation = world
                .get_mut::<Rotation>(*id)
                .expect("no rotation component on physics body");
            rotation.0 = now.0.deg;

            // Performing body synchronization
            let body = world.get_mut::<Body>(*id).unwrap();
            body.kind = now.1.kind;
            body.density = now.1.density;
            body.restitution = now.1.restitution;
            body.is_sensor = now.1.is_sensor;

            // Updating sync info
            handles.synced_pose = now.0;
            handles.synced_body = now.1;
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
