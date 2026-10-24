use carousel::{
    core::{
        Game, State,
        settings::{
            ClockSettings, DebugSettings, DrawSettings, PhysicsSettings, Settings, StageSettings,
            WindowSettings,
        },
    },
    draw::color::Color,
    stage::basic::{Position, Shape, ShapeKind},
};
use raylib::ffi::KeyboardKey;

struct MyGame;

impl Game for MyGame {
    fn start(&mut self, ctxt: &mut carousel::core::ctxt::Ctxt) {
        let _ = ctxt
            .world
            .entity()
            .with(Position(360, 240))
            .with(Shape(ShapeKind::Circle(10.0), Color::GREEN))
            .spawn();
    }

    fn update(&mut self, ctxt: &mut carousel::core::ctxt::Ctxt) {
        ctxt.world
            .query()
            .with::<Position>()
            .perform()
            .iter()
            .for_each(|e| {
                let mut delta = (0, 0);

                if ctxt.is_key_down(KeyboardKey::KEY_LEFT) {
                    delta.0 -= 10
                } else if ctxt.is_key_down(KeyboardKey::KEY_RIGHT) {
                    delta.0 += 10
                }

                if ctxt.is_key_down(KeyboardKey::KEY_UP) {
                    delta.1 -= 10
                } else if ctxt.is_key_down(KeyboardKey::KEY_DOWN) {
                    delta.1 += 10
                }

                let position = ctxt.world.get_mut::<Position>(*e).unwrap();
                position.0 += delta.0;
                position.1 += delta.1;
            });
    }
}

fn main() {
    let game = MyGame;
    let mut state = State::new(
        game,
        Settings::new(
            ClockSettings::new(120.0),
            WindowSettings::new("Movement", 720, 480),
            StageSettings::new(DrawSettings::new(Color::WHITE)),
            PhysicsSettings::default(),
            DebugSettings,
        ),
    );
    state.start_game();
}
