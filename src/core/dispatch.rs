use crate::{
    animation::{AnimationCommand, AnimationCtxt},
    assets::id::AudioId,
    audio::ctxt::AudioCommand,
    core::{color::Color, ctxt::Ctxt},
    draw::{command::DrawCommand, ctxt::DrawCtxt},
    ecs::entity::EntityId,
    physics::{PhysicsCommand, ctxt::PhysicsSyncCtxt},
    stage::{
        basic::{Audio, Line, Order, Position, Puppet, Rotation, Scale, Shape, ShapeKind, Sprite},
        physics::Body,
    },
};

/// Defines a single engine step dispatcher
pub struct Dispatcher<'ctxt> {
    /// Engine context reference
    ctxt: &'ctxt mut Ctxt,

    /// Draw commands queue
    draw_commands: Vec<DrawCommand>,

    /// Audio commands queue
    audio_commands: Vec<AudioCommand>,

    /// Physics commands queue
    physics_commands: Vec<PhysicsCommand>,

    /// Animation commands queue
    animation_commands: Vec<AnimationCommand>,
}

/// Dispatcher implementation
impl<'ctxt> Dispatcher<'ctxt> {
    /// Creates new dispatcher from context reference
    pub fn new(ctxt: &'ctxt mut Ctxt) -> Self {
        Self {
            ctxt,
            draw_commands: Vec::new(),
            audio_commands: Vec::new(),
            physics_commands: Vec::new(),
            animation_commands: Vec::new(),
        }
    }

    /// Enqueues rect shape draw command
    fn enqueue_rect_draw_command(
        &mut self,
        position: Position,
        rotation: Option<Rotation>,
        scale: Option<Scale>,
        width: i32,
        height: i32,
        color: Color,
    ) {
        // Preparing width and height by scale
        let (width, height) = match scale {
            Some(scale) => (
                (width as f32 * scale.0) as i32,
                (height as f32 * scale.0) as i32,
            ),
            None => (width, height),
        };

        // Preparing rotation with fallback to zero
        let rotation = rotation.map(|it| it.0).unwrap_or(0.0);

        self.draw_commands.push(DrawCommand::Rect {
            x: position.0,
            y: position.1,
            width,
            height,
            rotation,
            color: color.into(),
        });
    }

    /// Enqueues triangle draw command
    fn enqueue_triangle_draw_command(
        &mut self,
        position: Position,
        v1: (i32, i32),
        v2: (i32, i32),
        v3: (i32, i32),
        color: Color,
    ) {
        self.draw_commands.push(DrawCommand::Triangle {
            v1: (v1.0 + position.0, v1.1 + position.1),
            v2: (v2.0 + position.0, v2.1 + position.1),
            v3: (v3.0 + position.0, v3.1 + position.1),
            color: color.into(),
        });
    }

    /// Enqueues polygon draw command
    fn enqueue_poly_draw_command(
        &mut self,
        position: Position,
        sides: i32,
        radius: f32,
        rotation: Option<Rotation>,
        color: Color,
    ) {
        self.draw_commands.push(DrawCommand::Poly {
            x: position.0,
            y: position.1,
            sides,
            radius,
            rotation: rotation.map(|it| it.0).unwrap_or(0.0),
            color: color.into(),
        });
    }

    /// Enqueues cirlce shape draw command
    fn enqueue_cirlce_draw_command(
        &mut self,
        position: Position,
        scale: Option<Scale>,
        radius: f32,
        color: Color,
    ) {
        // Preparing radius by scale
        let radius = match scale {
            Some(scale) => radius * scale.0,
            None => radius,
        };

        self.draw_commands.push(DrawCommand::Circle {
            center_x: position.0,
            center_y: position.1,
            radius,
            color: color.into(),
        });
    }

    /// Enqueues shape draw command
    fn enqueue_shape_draw_command(
        &mut self,
        position: Position,
        rotation: Option<Rotation>,
        scale: Option<Scale>,
        shape: Shape,
    ) {
        match shape.0 {
            ShapeKind::Rect { width, height } => {
                self.enqueue_rect_draw_command(position, rotation, scale, width, height, shape.1)
            }

            ShapeKind::Triangle { v1, v2, v3 } => {
                self.enqueue_triangle_draw_command(position, v1, v2, v3, shape.1)
            }
            ShapeKind::Poly { sides, radius } => {
                self.enqueue_poly_draw_command(position, sides, radius, rotation, shape.1)
            }
            ShapeKind::Circle(radius) => {
                self.enqueue_cirlce_draw_command(position, scale, radius, shape.1)
            }
        }
    }

    /// Enqueues line draw command
    fn enqueue_line_draw_command(&mut self, position: Position, line: Line) {
        self.draw_commands.push(DrawCommand::Line {
            x1: line.x1 + position.0,
            y1: line.y1 + position.1,
            x2: line.x2 + position.0,
            y2: line.y2 + position.1,
            thick: line.thick,
            color: line.color.into(),
        });
    }

    /// Enqueues texture draw command
    fn enqueue_texture_draw_command(
        &mut self,
        position: Position,
        rotation: Option<Rotation>,
        scale: Option<Scale>,
        sprite: Sprite,
    ) {
        self.draw_commands.push(DrawCommand::Texture {
            x: position.0,
            y: position.1,
            scale: scale.map(|s| s.0).unwrap_or(1.0),
            rotation: rotation.map(|r| r.0).unwrap_or(0.0),
            id: sprite.0,
        });
    }

    /// Collects an entity draw commands
    fn collect_entity_draw_commands(&mut self, id: EntityId) {
        if let Some(shape) = self.ctxt.world.get::<Shape>(id).copied() {
            let position = self
                .ctxt
                .world
                .get::<Position>(id)
                .copied()
                .expect("no position component on drawable entity");
            let rotation = self.ctxt.world.get::<Rotation>(id).copied();
            let scale = self.ctxt.world.get::<Scale>(id).copied();

            self.enqueue_shape_draw_command(position, rotation, scale, shape);
        }

        if let Some(sprite) = self.ctxt.world.get::<Sprite>(id).copied() {
            let position = self
                .ctxt
                .world
                .get::<Position>(id)
                .copied()
                .expect("no position component on drawable entity");
            let rotation = self.ctxt.world.get::<Rotation>(id).copied();
            let scale = self.ctxt.world.get::<Scale>(id).copied();

            self.enqueue_texture_draw_command(position, rotation, scale, sprite);
        }

        if let Some(line) = self.ctxt.world.get::<Line>(id).copied() {
            let position = self
                .ctxt
                .world
                .get::<Position>(id)
                .copied()
                .expect("no position component on drawable entity");

            self.enqueue_line_draw_command(position, line);
        }
    }

    /// Queries all the drawable entities sorted by order component
    fn query_draw_entities(&mut self) -> Vec<EntityId> {
        let mut entities = self.ctxt.world.query().with::<Position>().perform();
        entities.sort_by_key(|e| self.ctxt.world.get::<Order>(*e).map(|it| it.0).unwrap_or(0));
        entities
    }

    /// Collects all the draw commands
    fn collect_draw_commands(&mut self) {
        self.draw_commands.push(DrawCommand::ClearBackground(
            self.ctxt.stage.settings.draw.background_color.into(),
        ));

        for entity in self.query_draw_entities() {
            self.collect_entity_draw_commands(entity)
        }
    }

    /// Enqueues audio play command
    fn enqueue_audio_play_command(&mut self, id: AudioId) {
        let audio = self
            .ctxt
            .assets
            .get_audio(id)
            .expect(&format!("no audio matching id: `{id:?}`"))
            .clone();

        self.audio_commands.push(AudioCommand::Play(audio));
    }

    /// Collects an entity audio commands
    fn collect_entity_audio_commands(&mut self, id: EntityId) {
        if let Some(audio) = self.ctxt.world.get::<Audio>(id).copied() {
            self.enqueue_audio_play_command(audio.0);
            self.ctxt.world.despawn(id);
        }
    }

    /// Queries all the playable entities sorted by order component
    fn query_audio_entities(&mut self) -> Vec<EntityId> {
        let mut entities = self.ctxt.world.query().with::<Audio>().perform();
        entities.sort_by_key(|e| self.ctxt.world.get::<Order>(*e).map(|it| it.0).unwrap_or(0));
        entities
    }

    /// Collects all the audio commands
    fn collect_audio_commands(&mut self) {
        self.audio_commands.push(AudioCommand::Clean);

        for entity in self.query_audio_entities() {
            self.collect_entity_audio_commands(entity)
        }
    }

    /// Enqueues physics rigid body register command
    fn enqueue_physics_body_register_command(&mut self, id: EntityId, body: Body) {
        self.physics_commands.push(PhysicsCommand::Body {
            id,
            kind: body.kind,
            is_sensor: body.is_sensor,
            shape: body.shape,
            restitution: body.restitution,
            density: body.density,
        })
    }

    /// Collects an entity physics commands
    fn collect_entity_physics_commands(&mut self, id: EntityId) {
        if let Some(rb) = self.ctxt.world.get::<Body>(id).cloned() {
            self.enqueue_physics_body_register_command(id, rb);
        }
    }

    /// Queries all the physics entities sorted by order component
    fn query_physics_entities(&mut self) -> Vec<EntityId> {
        let mut entities = self.ctxt.world.query().with::<Body>().perform();
        entities.sort_by_key(|e| self.ctxt.world.get::<Order>(*e).map(|it| it.0).unwrap_or(0));
        entities
    }

    /// Collects all the physics commands
    fn collect_physics_commands(&mut self) {
        for entity in self.query_physics_entities() {
            self.collect_entity_physics_commands(entity)
        }

        self.physics_commands.push(PhysicsCommand::Step);
    }

    /// Enqueues animation step command
    fn enqueue_animation_step_command(&mut self, id: EntityId) {
        self.animation_commands.push(AnimationCommand::Step(id))
    }

    /// Collects an entity animation commands
    fn collect_entity_animation_commands(&mut self, id: EntityId) {
        self.enqueue_animation_step_command(id);
    }

    /// Queries all the puppet entities sorted by order component
    fn query_puppet_entities(&mut self) -> Vec<EntityId> {
        let mut entities = self.ctxt.world.query().with::<Puppet>().perform();
        entities.sort_by_key(|e| self.ctxt.world.get::<Order>(*e).map(|it| it.0).unwrap_or(0));
        entities
    }

    /// Collects all the animation commands
    fn collect_animation_commands(&mut self) {
        for entity in self.query_puppet_entities() {
            self.collect_entity_animation_commands(entity)
        }
    }

    /// Collects all the entities commands
    pub fn collect(&mut self) {
        self.collect_draw_commands();
        self.collect_audio_commands();
        self.collect_physics_commands();
        self.collect_animation_commands();
    }

    /// Dispatches all the draw commands
    fn dispatch_draw_commands(&mut self) {
        let mut draw_ctxt = DrawCtxt::new(self.ctxt);
        let draw_commands = std::mem::take(&mut self.draw_commands);
        draw_ctxt.perform(draw_commands);
    }

    /// Dispatches all the audio commands
    fn dispatch_audio_commands(&mut self) {
        let audio_ctxt = &mut self.ctxt.audio;
        let audio_commands = std::mem::take(&mut self.audio_commands);
        audio_ctxt.perform(audio_commands);
    }

    /// Dispatches all the physics commands
    fn dispatch_physics_commands(&mut self) {
        let physics_ctxt = &mut self.ctxt.physics;
        let mut physics_step_ctxt = PhysicsSyncCtxt::new(&mut self.ctxt.world, physics_ctxt);
        let physics_commands = std::mem::take(&mut self.physics_commands);
        physics_step_ctxt.perform(physics_commands);
    }

    /// Dispatches all the animation commands
    fn dispatch_animation_commands(&mut self) {
        let mut animation_ctxt = AnimationCtxt::new(self.ctxt);
        let animation_commands = std::mem::take(&mut self.animation_commands);
        animation_ctxt.perform(animation_commands);
    }

    /// Dispatches all the entities updates
    pub fn dispatch(&mut self) {
        self.dispatch_draw_commands();
        self.dispatch_audio_commands();
        self.dispatch_physics_commands();
        self.dispatch_animation_commands();
    }
}
