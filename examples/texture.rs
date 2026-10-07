use rail::{
    core::{
        Game, State,
        settings::{ClockSettings, DebugSettings, Settings, WindowSettings},
    },
    stage::basic::{Position, Scale, Sprite},
};
use std::path::PathBuf;

struct MyGame {
    a: f32,
}

impl Game for MyGame {
    fn start(&mut self, ctxt: &mut rail::core::ctxt::Ctxt) {
        let texture = ctxt
            .texture(PathBuf::from("examples/assets/squirrel.png"))
            .unwrap();
        let _ = ctxt
            .world
            .spawn((Position(360, 240), Scale(0.05), Sprite(texture)));
    }

    fn update(&mut self, ctxt: &mut rail::core::ctxt::Ctxt) {
        let center_x = 360.0;
        let center_y = 240.0;
        let radius = 100.0;

        let x = center_x + self.a.cos() * radius;
        let y = center_y + self.a.sin() * radius;

        ctxt.world.query::<(Position,)>().iter().for_each(|e| {
            *ctxt.world.get_mut::<Position>(*e).unwrap() =
                Position(x.round() as i32, y.round() as i32);
        });

        self.a += 0.05;
    }
}

fn main() {
    let game = MyGame { a: 0f32 };
    let mut state = State::new(
        game,
        Settings::new(
            ClockSettings::new(30.0),
            WindowSettings::new("Texture", 720, 480),
            DebugSettings,
        ),
    );
    state.start_game();
}
