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
use raylib::ffi::MouseButton;

struct MyGame;
impl Game for MyGame {
    fn start(&mut self, ctxt: &mut carousel::core::ctxt::Ctxt) {
        let _ = ctxt
            .world
            .entity()
            .with(Position(360, 400))
            .with(Rotation(0.0))
            .with(Shape(
                ShapeKind::Rect {
                    width: 300,
                    height: 50,
                },
                Color::RED,
            ))
            .with(Body::new(
                BodyShape::Cuboid(300.0, 50.0),
                BodyKind::Fixed,
                false,
                0.0,
                1.0,
            ))
            .spawn();
    }

    fn update(&mut self, ctxt: &mut carousel::core::ctxt::Ctxt) {
        if ctxt.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) {
            for i in 0..10 {
                let pos = ctxt.mouse_position();
                let _ = ctxt
                    .world
                    .entity()
                    .with(Position(pos.0 + i * 10, pos.1))
                    .with(Rotation(0.0))
                    .with(Shape(ShapeKind::Circle(10.0), Color::GREEN))
                    .with(Body::new(
                        BodyShape::Ball(10.0),
                        BodyKind::Dynamic,
                        false,
                        1.5,
                        1.0,
                    ))
                    .spawn();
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
