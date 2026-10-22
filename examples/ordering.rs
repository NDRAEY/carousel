use carousel::core::color::Color;
use carousel::{
    core::{
        Game, State,
        settings::{
            ClockSettings, DebugSettings, DrawSettings, PhysicsSettings, Settings, StageSettings,
            WindowSettings,
        },
    },
    stage::basic::{Order, Position, Shape, ShapeKind},
};

struct MyGame;
impl Game for MyGame {
    fn start(&mut self, ctxt: &mut carousel::core::ctxt::Ctxt) {
        let _ = ctxt
            .world
            .entity()
            .with(Position(335, 100))
            .with(Order(0))
            .with(Shape(ShapeKind::Circle(50.0), Color::GREEN));
        let _ = ctxt
            .world
            .entity()
            .with(Position(375, 100))
            .with(Order(0))
            .with(Shape(ShapeKind::Circle(50.0), Color::RED));
        let _ = ctxt
            .world
            .entity()
            .with(Position(335, 400))
            .with(Order(0))
            .with(Shape(ShapeKind::Circle(50.0), Color::GREEN));
        let _ = ctxt
            .world
            .entity()
            .with(Position(375, 400))
            .with(Order(0))
            .with(Shape(ShapeKind::Circle(50.0), Color::RED));
    }

    fn update(&mut self, _: &mut carousel::core::ctxt::Ctxt) {}
}

fn main() {
    let game = MyGame;
    let mut state = State::new(
        game,
        Settings::new(
            ClockSettings::new(30.0),
            WindowSettings::new("Hello, world", 720, 480),
            StageSettings::new(DrawSettings::new(Color::DARKCYAN)),
            PhysicsSettings::default(),
            DebugSettings,
        ),
    );
    state.start_game();
}
