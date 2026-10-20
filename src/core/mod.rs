//! This module contains core functionality of the engine.
//!
//! This module provides the engine context, game lifecycle,
//! and other functionality required to run a game.

pub mod animation;
pub mod assets;
pub mod audio;
pub mod clock;
pub mod color;
pub mod ctxt;
pub mod dispatch;
pub mod draw;
pub mod physics;
pub mod settings;

use crate::core::{ctxt::Ctxt, dispatch::Dispatcher, settings::Settings};

/// Represents the current state of the engine
/// Owns a game and engine context
pub struct State<G: Game> {
    /// A game itself
    game: G,

    /// Engine context
    ctxt: Ctxt,
}

/// Engine state implementation
impl<G: Game> State<G> {
    /// Creates a new engine state
    pub fn new(game: G, settings: Settings) -> Self {
        Self {
            game,
            ctxt: Ctxt::new(settings),
        }
    }

    /// Performs a game lifecycle step
    fn step(&mut self) {
        // 0. Start clock tick
        self.ctxt.clock.begin();

        // 1. Perform user's update function
        self.game.update(&mut self.ctxt);

        // 2. Preparing dispatcher
        let mut dispatcher = Dispatcher::new(&mut self.ctxt);

        // 3. Collecting commands for dispatch
        dispatcher.collect();

        // 4. Dispatching commands
        dispatcher.dispatch();

        // 5. Perform user's late update function
        self.game.late_update(&mut self.ctxt);

        // 6. End clock tick
        self.ctxt.clock.end();
    }

    /// Starts the game loop
    pub fn start_game(&mut self) {
        self.game.start(&mut self.ctxt);
        self.step();
        self.game.late_start(&mut self.ctxt);

        while !self.ctxt.raylib.handle.window_should_close() {
            self.step();
        }
    }
}

/// Defines the game lifecycle.
pub trait Game {
    /// Called once when the game starts.
    fn start(&mut self, ctxt: &mut Ctxt);

    /// Called once after first update.
    fn late_start(&mut self, _ctxt: &mut Ctxt) {}

    /// Called once per frame before redraw.
    fn update(&mut self, ctxt: &mut Ctxt);

    /// Called once per frame after redraw.
    fn late_update(&mut self, _ctxt: &mut Ctxt) {}
}
