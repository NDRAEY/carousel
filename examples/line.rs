use carousel::core::color::Color;
use carousel::{
    core::{
        Game, State,
        settings::{
            ClockSettings, DebugSettings, DrawSettings, PhysicsSettings, Settings, StageSettings,
            WindowSettings,
        },
    },
    stage::basic::{Line, Position},
};
struct MyGame;

impl Game for MyGame {
    fn start(&mut self, ctxt: &mut carousel::core::ctxt::Ctxt) {
        let _ = ctxt
            .world
            .entity()
            .with(Position(360, 240))
            .with(Line {
                x1: 10,
                y1: 10,
                x2: 200,
                y2: 200,
                thick: 5.0,
                color: Color::BLUE,
            })
            .spawn();
    }

    fn update(&mut self, _: &mut carousel::core::ctxt::Ctxt) {}
}

fn main() {
    let game = MyGame;
    let mut state = State::new(
        game,
        Settings::new(
            ClockSettings::new(30.0),
            WindowSettings::new("Texture", 720, 480),
            StageSettings::new(DrawSettings::new(Color::WHITE)),
            PhysicsSettings::default(),
            DebugSettings,
        ),
    );
    state.start_game();
}
