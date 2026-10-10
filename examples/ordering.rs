use rail::{
    core::{
        Game, State,
        settings::{
            ClockSettings, DebugSettings, DrawSettings, PhysicsSettings, Settings, StageSettings,
            WindowSettings,
        },
    },
    stage::basic::{Order, Position, Shape, ShapeKind},
};
use raylib::ffi::Color;

struct MyGame;
impl Game for MyGame {
    fn start(&mut self, ctxt: &mut rail::core::ctxt::Ctxt) {
        let _ = ctxt.world.spawn((
            Position(335, 100),
            Order(0),
            Shape(ShapeKind::Circle(50.0), Color::GREEN),
        ));
        let _ = ctxt.world.spawn((
            Position(375, 100),
            Order(1),
            Shape(ShapeKind::Circle(50.0), Color::RED),
        ));
        let _ = ctxt.world.spawn((
            Position(335, 400),
            Order(1),
            Shape(ShapeKind::Circle(50.0), Color::GREEN),
        ));
        let _ = ctxt.world.spawn((
            Position(375, 400),
            Order(0),
            Shape(ShapeKind::Circle(50.0), Color::RED),
        ));
    }

    fn update(&mut self, _: &mut rail::core::ctxt::Ctxt) {}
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
