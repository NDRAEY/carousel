use crate::{
    ecs::{World, entity::EntityId},
    physics::ctxt::PhysicsSyncCtxt,
    stage::{
        basic::{Position, Rotation},
        physics::{Body, BodyKind, BodyShape},
    },
};
use rapier2d::{
    dynamics::{RigidBodyBuilder, RigidBodyHandle, RigidBodyType},
    geometry::{ColliderBuilder, ColliderHandle},
    math::{Pose2, Vec2},
    pipeline::PhysicsWorld,
};

/// Defines a body handles
#[allow(unused)]
pub(super) struct BodyHandles {
    pub rb: RigidBodyHandle,
    pub col: ColliderHandle,

    /// Last synchronized snapshot
    pub snapshot: BodySnapshot,
}

/// Defines a synced pose for world from physics world.
/// Used to answer a question: is there any pose changes?
#[derive(Clone, Copy, PartialEq)]
struct SyncedPose {
    x: i32,
    y: i32,
    deg: f32,
}

/// Defines a synced body for world from physics world.
/// Used to answer a question: is there any body changes?
#[derive(Clone, Copy, PartialEq)]
struct SyncedBody {
    kind: BodyKind,
    is_sensor: bool,
    restitution: f32,
    density: f32,
}

/// Defines a synchronization snapshot that
/// contains synced body and pose information
#[derive(Clone, Copy, PartialEq)]
pub(super) struct BodySnapshot {
    pose: SyncedPose,
    body: SyncedBody,
}

/// Synchronization implementation
impl<'ctxt> PhysicsSyncCtxt<'ctxt> {
    /// Converts a body kind into a rigid body builder
    fn body_kind_to_body_builder(kind: BodyKind) -> RigidBodyBuilder {
        match kind {
            BodyKind::Dynamic => RigidBodyBuilder::dynamic(),
            BodyKind::Fixed => RigidBodyBuilder::fixed(),
            BodyKind::Kinematic => RigidBodyBuilder::kinematic_position_based(),
        }
    }

    /// Converts body kind to body type
    fn body_kind_to_body_type(kind: BodyKind) -> RigidBodyType {
        match kind {
            BodyKind::Dynamic => RigidBodyType::Dynamic,
            BodyKind::Fixed => RigidBodyType::Fixed,
            BodyKind::Kinematic => RigidBodyType::KinematicPositionBased,
        }
    }

    /// Converts rigid body type to body kind
    fn rigid_body_type_to_body_kind(kind: RigidBodyType) -> BodyKind {
        match kind {
            RigidBodyType::Dynamic => BodyKind::Dynamic,
            RigidBodyType::Fixed => BodyKind::Fixed,
            RigidBodyType::KinematicPositionBased => BodyKind::Kinematic,
            other => panic!("`{other:?}` body type is not supported"),
        }
    }

    /// Converts shape to collider builder
    fn body_shape_to_collider_builder(shape: BodyShape) -> ColliderBuilder {
        match shape {
            BodyShape::Ball(r) => ColliderBuilder::ball(r),
            BodyShape::Cuboid(w, h) => ColliderBuilder::cuboid(w / 2.0, h / 2.0),
            BodyShape::Capsule(h, r) => ColliderBuilder::capsule_y(h / 2.0, r),
            BodyShape::Poly { vertices, indices } => ColliderBuilder::polyline(vertices, indices),
        }
    }

    /// Registers an entity body on the physics side
    pub(super) fn register_body(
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
        let collider_builder = Self::body_shape_to_collider_builder(shape);

        // Registering body
        self.ctxt.insert(
            id,
            (
                Self::body_kind_to_body_builder(kind).pose(pose).build(),
                collider_builder
                    .restitution(restitution)
                    .density(density)
                    .sensor(is_sensor)
                    .build(),
            ),
            BodySnapshot {
                pose: SyncedPose {
                    x: position.0,
                    y: position.1,
                    deg: rotation.0,
                },
                body: SyncedBody {
                    kind,
                    is_sensor,
                    restitution,
                    density,
                },
            },
        );
    }

    /// Takes entity synchronization snapshot from a ECS world
    fn take_body_snapshot_from_world(world: &World, id: EntityId) -> Option<BodySnapshot> {
        // Getting position, rotation and body
        let (position, rotation) = (
            match world.get::<Position>(id) {
                Some(pos) => pos,
                None => return None,
            },
            match world.get::<Rotation>(id) {
                Some(pos) => pos,
                None => return None,
            },
        );
        let body = match world.get::<Body>(id) {
            Some(body) => body,
            None => return None,
        };

        // Preparing new snapshot
        Some(BodySnapshot {
            pose: SyncedPose {
                x: position.0,
                y: position.1,
                deg: rotation.0,
            },
            body: SyncedBody {
                kind: body.kind,
                is_sensor: body.is_sensor,
                restitution: body.restitution,
                density: body.density,
            },
        })
    }

    /// Takes entity synchronization snapshot from physics world
    fn take_body_snapshot_from_physics(
        world: &PhysicsWorld,
        handles: &BodyHandles,
    ) -> BodySnapshot {
        // Getting body and collider
        let body = &world.bodies[handles.rb];
        let col = &world.colliders[handles.col];

        // Getting entity pose
        let pose = body.position();

        // Preparing new snapshot
        BodySnapshot {
            pose: SyncedPose {
                x: pose.translation.x as i32,
                y: pose.translation.y as i32,
                deg: pose.rotation.angle().to_degrees(),
            },
            body: SyncedBody {
                kind: Self::rigid_body_type_to_body_kind(body.body_type()),
                is_sensor: col.is_sensor(),
                restitution: col.restitution(),
                density: col.density(),
            },
        }
    }

    /// Synchronizes ECS poses to a physics ones
    ///
    /// # Panics
    /// Panics if no position or rotation component on physics body
    ///
    pub(super) fn sync_to_physics(&mut self) {
        let Self { ctxt, world } = self;

        // Iterating over handles for sync
        let mut for_removal = Vec::new();
        for (id, handles) in ctxt.handles.iter_mut() {
            let now = match Self::take_body_snapshot_from_world(world, *id) {
                Some(snapshot) => snapshot,
                // Marking entity for removal on snapshot failure
                None => {
                    for_removal.push(*id);
                    continue;
                }
            };

            // Checking for changes in poses
            if now == handles.snapshot {
                continue;
            }

            // Performing synchronization
            let rb = &mut ctxt.world.bodies[handles.rb];
            rb.set_position(
                Pose2::new(
                    Vec2::new(now.pose.x as f32, now.pose.y as f32),
                    now.pose.deg.to_radians(),
                ),
                true,
            );
            let col = &mut ctxt.world.colliders[handles.col];
            col.set_restitution(now.body.restitution);
            col.set_density(now.body.density);
            col.set_sensor(now.body.is_sensor);

            // Zeroing out linear and angular velocity
            rb.set_linvel(Vec2::ZERO, true);
            rb.set_angvel(0.0, true);
            rb.set_body_type(Self::body_kind_to_body_type(now.body.kind), true);

            // Saving snapshot
            handles.snapshot = now;
        }

        // Removing entities marked for removal
        for entity in for_removal {
            if let Some(h) = ctxt.handles.remove(&entity) {
                ctxt.collider_to_entity.remove(&h.col);
                ctxt.world.remove_body(h.rb);
            }
        }
    }

    /// Synchronizes physics poses to a ECS ones
    ///
    /// # Panics
    /// Panics if no position or rotation component on physics body
    ///
    pub(super) fn sync_from_physics(&mut self) {
        // Deconstructing fields borrow to not clone handles
        let Self { world, ctxt } = self;

        // Iterating over handles for sync
        for (id, handles) in ctxt.handles.iter_mut() {
            // Skipping sleeping bodies
            if ctxt.world.bodies[handles.rb].is_sleeping() {
                continue;
            }

            // Taking body snapshot
            let now = Self::take_body_snapshot_from_physics(&ctxt.world, handles);

            // Checking for changes in poses
            if now == handles.snapshot {
                continue;
            }

            // Performing pose synchronization
            let position = world
                .get_mut::<Position>(*id)
                .expect("no position component on physics body");
            position.0 = now.pose.x;
            position.1 = now.pose.y;
            let rotation = world
                .get_mut::<Rotation>(*id)
                .expect("no rotation component on physics body");
            rotation.0 = now.pose.deg;

            // Performing body synchronization
            let body = world.get_mut::<Body>(*id).unwrap();
            body.kind = now.body.kind;
            body.density = now.body.density;
            body.restitution = now.body.restitution;
            body.is_sensor = now.body.is_sensor;

            // Updating sync info
            handles.snapshot = now;
        }
    }
}
