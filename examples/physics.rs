use rail::{
    core::{
        Game, State,
        settings::{
            ClockSettings, DebugSettings, DrawSettings, PhysicsSettings, Settings, StageSettings,
            WindowSettings,
        },
    },
    stage::{
        basic::{Position, Rotation, Shape, ShapeKind},
        physics::{Body, BodyKind, BodyShape},
    },
};
use raylib::ffi::{Color, MouseButton};

struct MyGame;
impl Game for MyGame {
    fn start(&mut self, ctxt: &mut rail::core::ctxt::Ctxt) {
        let _ = ctxt.world.spawn((
            Position(360, 240),
            Rotation(0.0),
            Shape(ShapeKind::Circle(10.0), Color::GREEN),
            Body::new(BodyShape::Ball(10.0), BodyKind::Dynamic, false, 1.5, 1.0),
        ));
        let _ = ctxt.world.spawn((
            Position(370, 250),
            Rotation(0.0),
            Shape(ShapeKind::Circle(10.0), Color::GREEN),
            Body::new(BodyShape::Ball(10.0), BodyKind::Dynamic, false, 1.5, 1.0),
        ));
        let _ = ctxt.world.spawn((
            Position(380, 240),
            Rotation(0.0),
            Shape(ShapeKind::Circle(10.0), Color::GREEN),
            Body::new(BodyShape::Ball(10.0), BodyKind::Dynamic, false, 1.5, 1.0),
        ));
        let _ = ctxt.world.spawn((
            Position(390, 240),
            Rotation(0.0),
            Shape(ShapeKind::Circle(10.0), Color::GREEN),
            Body::new(BodyShape::Ball(10.0), BodyKind::Dynamic, false, 1.5, 1.0),
        ));
        let _ = ctxt.world.spawn((
            Position(400, 240),
            Rotation(0.0),
            Shape(ShapeKind::Circle(10.0), Color::GREEN),
            Body::new(BodyShape::Ball(10.0), BodyKind::Dynamic, false, 1.5, 1.0),
        ));
        let _ = ctxt.world.spawn((
            Position(400, 290),
            Rotation(50.0),
            Shape(
                ShapeKind::Rect {
                    width: 100,
                    height: 20,
                },
                Color::RED,
            ),
            Body::new(
                BodyShape::Cuboid(100.0, 20.0),
                BodyKind::Dynamic,
                false,
                1.5,
                1.0,
            ),
        ));
        let _ = ctxt.world.spawn((
            Position(400, 90),
            Rotation(50.0),
            Shape(
                ShapeKind::Rect {
                    width: 100,
                    height: 20,
                },
                Color::RED,
            ),
            Body::new(
                BodyShape::Cuboid(100.0, 20.0),
                BodyKind::Dynamic,
                false,
                1.5,
                1.0,
            ),
        ));
        let _ = ctxt.world.spawn((
            Position(360, 400),
            Rotation(0.0),
            Shape(
                ShapeKind::Rect {
                    width: 300,
                    height: 50,
                },
                Color::RED,
            ),
            Body::new(
                BodyShape::Cuboid(300.0, 50.0),
                BodyKind::Fixed,
                false,
                0.0,
                1.0,
            ),
        ));
    }

    fn update(&mut self, ctxt: &mut rail::core::ctxt::Ctxt) {
        if ctxt.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) {
            for i in 0..10 {
                let pos = ctxt.mouse_position();
                let _ = ctxt.world.spawn((
                    Position(pos.0 + i * 10, pos.1),
                    Rotation(0.0),
                    Shape(ShapeKind::Circle(10.0), Color::GREEN),
                    Body::new(BodyShape::Ball(10.0), BodyKind::Dynamic, false, 1.5, 1.0),
                ));
            }
        }
    }
}

fn main() {
    let game = MyGame;
    let mut state = State::new(
        game,
        Settings::new(
            ClockSettings::new(30.0),
            WindowSettings::new("Hello, world", 720, 480),
            StageSettings::new(DrawSettings::new(Color::WHITE)),
            PhysicsSettings::default(),
            DebugSettings,
        ),
    );
    state.start_game();
}
