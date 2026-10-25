use carousel::{
    core::{
        Game, State,
        settings::{
            ClockSettings, DebugSettings, DrawSettings, PhysicsSettings, Settings, StageSettings,
            WindowSettings,
        },
    },
    draw::color::Color,
    stage::basic::Audio,
};
use std::path::PathBuf;

struct MyGame;
impl Game for MyGame {
    fn start(&mut self, ctxt: &mut carousel::core::ctxt::Ctxt) {
        let sound = ctxt
            .audio(PathBuf::from("examples/assets/megalovania.mp3"))
            .unwrap();
        let _ = ctxt.world.entity().with(Audio(sound)).spawn();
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
            StageSettings::new(DrawSettings::new(Color::WHITE)),
            PhysicsSettings::default(),
            DebugSettings,
        ),
    );
    state.start_game();
}
