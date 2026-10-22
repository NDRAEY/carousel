use carousel::core::color::Color;
use carousel::{
    core::{
        Game, State,
        settings::{
            ClockSettings, DebugSettings, DrawSettings, PhysicsSettings, Settings, StageSettings,
            WindowSettings,
        },
    },
    stage::basic::{Position, Shape, ShapeKind},
};

struct MyGame;
impl Game for MyGame {
    fn start(&mut self, ctxt: &mut carousel::core::ctxt::Ctxt) {
        let _ = ctxt
            .world
            .entity()
            .with(Position(320, 240))
            .with(Shape(ShapeKind::Circle(10.0), Color::GREEN))
            .spawn();
        let _ = ctxt
            .world
            .entity()
            .with(Position(340, 240))
            .with(Shape(
                ShapeKind::Poly {
                    sides: 5,
                    radius: 10.0,
                },
                Color::GREEN,
            ))
            .spawn();
        let _ = ctxt
            .world
            .entity()
            .with(Position(360, 240))
            .with(Shape(
                ShapeKind::Triangle {
                    v1: (-10, -10),
                    v2: (0, 10),
                    v3: (10, -10),
                },
                Color::GREEN,
            ))
            .spawn();
        let _ = ctxt
            .world
            .entity()
            .with(Position(380, 240))
            .with(Shape(
                ShapeKind::Rect {
                    width: 20,
                    height: 20,
                },
                Color::GREEN,
            ))
            .spawn();
    }

    fn update(&mut self, _ctxt: &mut carousel::core::ctxt::Ctxt) {}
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
