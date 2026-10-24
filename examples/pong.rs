use carousel::{
    core::{
        Game, State,
        settings::{
            ClockSettings, DebugSettings, DrawSettings, PhysicsSettings, Settings, StageSettings,
            WindowSettings,
        },
    },
    draw::color::Color,
    stage::{
        basic::{Position, Rotation, Shape, ShapeKind},
        physics::{Body, BodyKind, BodyShape},
    },
};
use raylib::ffi::KeyboardKey;

/// Left wall marker
struct LeftWall;

/// Right wall marker
struct RightWall;

/// Reset marker
struct Reset;

/// Ball market
struct Ball;

/// Ping pong!
struct PingPong {
    left_direction: i32,
    right_direction: i32,
    top_constraint: i32,
    bottom_constaint: i32,
    ball_speed: f32,
    wall_speed: i32,
}

/// Ping pong implementation
impl Game for PingPong {
    fn start(&mut self, ctxt: &mut carousel::core::ctxt::Ctxt) {
        let _ = ctxt
            .world
            .entity()
            .with(Position(10, 240))
            .with(Rotation(0.0))
            .with(Shape(
                ShapeKind::Rect {
                    width: 20,
                    height: 120,
                },
                Color::RED,
            ))
            .with(Body::new(
                BodyShape::Capsule(120.0, 10.0),
                BodyKind::Fixed,
                false,
                1.0,
                0.0,
            ))
            .with(LeftWall)
            .spawn();
        let _ = ctxt
            .world
            .entity()
            .with(Position(710, 240))
            .with(Rotation(0.0))
            .with(Shape(
                ShapeKind::Rect {
                    width: 20,
                    height: 120,
                },
                Color::RED,
            ))
            .with(Body::new(
                BodyShape::Capsule(120.0, 10.0),
                BodyKind::Fixed,
                false,
                1.0,
                0.0,
            ))
            .with(RightWall)
            .spawn();
        let _ = ctxt
            .world
            .entity()
            .with(Position(360, 0))
            .with(Rotation(0.0))
            .with(Shape(
                ShapeKind::Rect {
                    width: 1000,
                    height: 20,
                },
                Color::RED,
            ))
            .with(Body::new(
                BodyShape::Cuboid(1000.0, 20.0),
                BodyKind::Fixed,
                false,
                1.0,
                0.0,
            ))
            .spawn();
        let _ = ctxt
            .world
            .entity()
            .with(Position(360, 480))
            .with(Rotation(0.0))
            .with(Shape(
                ShapeKind::Rect {
                    width: 1000,
                    height: 20,
                },
                Color::RED,
            ))
            .with(Body::new(
                BodyShape::Cuboid(1000.0, 20.0),
                BodyKind::Fixed,
                false,
                1.0,
                0.0,
            ))
            .spawn();
        let _ = ctxt
            .world
            .entity()
            .with(Position(0, 240))
            .with(Rotation(0.0))
            .with(Shape(
                ShapeKind::Rect {
                    width: 20,
                    height: 1000,
                },
                Color::RED,
            ))
            .with(Body::new(
                BodyShape::Cuboid(20.0, 1000.0),
                BodyKind::Fixed,
                true,
                1.0,
                0.0,
            ))
            .with(Reset)
            .spawn();
        let _ = ctxt
            .world
            .entity()
            .with(Position(720, 240))
            .with(Rotation(0.0))
            .with(Shape(
                ShapeKind::Rect {
                    width: 20,
                    height: 1000,
                },
                Color::RED,
            ))
            .with(Body::new(
                BodyShape::Cuboid(20.0, 1000.0),
                BodyKind::Fixed,
                true,
                1.0,
                0.0,
            ))
            .with(Reset)
            .spawn();
        let _ = ctxt
            .world
            .entity()
            .with(Position(360, 240))
            .with(Rotation(0.0))
            .with(Shape(ShapeKind::Circle(10.0), Color::GREEN))
            .with(Body::new(
                BodyShape::Ball(10.0),
                BodyKind::Dynamic,
                false,
                1.0,
                1.0,
            ))
            .with(Ball)
            .spawn();
    }

    fn late_start(&mut self, ctxt: &mut carousel::core::ctxt::Ctxt) {
        let ball = ctxt
            .world
            .query()
            .with::<Ball>()
            .perform()
            .first()
            .cloned()
            .unwrap();
        ctxt.physics.set_velocity(
            ball,
            (
                self.ball_speed * rand::random_range(-1.0..1.0),
                self.ball_speed / 2.0 * rand::random_range(-1.0..1.0),
            ),
        );
    }

    fn update(&mut self, ctxt: &mut carousel::core::ctxt::Ctxt) {
        // Calculating left and right wall directions
        if ctxt.is_key_pressed(KeyboardKey::KEY_W) {
            self.left_direction = 1
        }
        if ctxt.is_key_pressed(KeyboardKey::KEY_S) {
            self.left_direction = -1
        }
        if ctxt.is_key_pressed(KeyboardKey::KEY_UP) {
            self.right_direction = 1
        }
        if ctxt.is_key_pressed(KeyboardKey::KEY_DOWN) {
            self.right_direction = -1
        }

        // Getting left wall and position
        let left = ctxt
            .world
            .query()
            .with::<LeftWall>()
            .perform()
            .first()
            .cloned()
            .unwrap();
        let left_pos = ctxt.world.get_mut::<Position>(left).unwrap();

        // Constraining left wall
        if left_pos.1 > self.bottom_constaint {
            self.left_direction = 1
        } else if left_pos.1 < self.top_constraint {
            self.left_direction = -1
        }

        // Moving left wall
        left_pos.1 -= self.wall_speed * self.left_direction;

        // Getting right wall and position
        let right = ctxt
            .world
            .query()
            .with::<RightWall>()
            .perform()
            .first()
            .cloned()
            .unwrap();
        let right_pos = ctxt.world.get_mut::<Position>(right).unwrap();

        // Constraining right wall
        if right_pos.1 > self.bottom_constaint {
            self.right_direction = 1
        } else if right_pos.1 < self.top_constraint {
            self.right_direction = -1
        }

        // Moving right wall
        right_pos.1 -= self.wall_speed * self.right_direction;
    }

    fn late_update(&mut self, ctxt: &mut carousel::core::ctxt::Ctxt) {
        // Getting a ball
        let ball = ctxt
            .world
            .query()
            .with::<Ball>()
            .perform()
            .first()
            .cloned()
            .unwrap();

        // Checking intersections with ball and resets
        let resets = ctxt.world.query().with::<Reset>().perform();
        for reset in resets {
            // If found => resetting
            if ctxt.physics.intersects(ball, reset) {
                ctxt.physics.set_position(ball, (360.0, 240.0), 0.0);
                ctxt.physics.set_velocity(
                    ball,
                    (
                        self.ball_speed * rand::random_range(-1.0..1.0),
                        self.ball_speed / 2.0 * rand::random_range(-1.0..1.0),
                    ),
                );
                ctxt.physics.wake_up(ball, true);
                return;
            }
        }

        // Calculating velocity length
        let (vx, vy) = ctxt.physics.get_velocity(ball);
        let len = ((vx * vx + vy * vy) as f32).sqrt();

        // Calculataing ball speed coefficient
        let k = self.ball_speed / len;

        // Updating velocity
        ctxt.physics
            .set_velocity(ball, (vx as f32 * k, vy as f32 * k));
    }
}

fn main() {
    let game = PingPong {
        left_direction: -1,
        right_direction: 1,
        top_constraint: 30,
        bottom_constaint: 450,
        ball_speed: 100.0,
        wall_speed: 10,
    };
    let mut state = State::new(
        game,
        Settings::new(
            ClockSettings::new(30.0),
            WindowSettings::new("Hello, world", 720, 480),
            StageSettings::new(DrawSettings::new(Color::WHITE)),
            PhysicsSettings::new((0.0, 0.0), 1.0 / 6.0),
            DebugSettings,
        ),
    );
    state.start_game();
}
