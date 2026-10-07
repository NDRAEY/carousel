//! This module contains core functionality of the engine.
//!
//! This module provides the engine context, game lifecycle,
//! and other functionality required to run a game.

pub mod assets;
pub mod clock;
pub mod ctxt;
pub mod dispatch;
pub mod draw;
pub mod settings;

use crate::core::{
    ctxt::{Ctxt, RaylibCtxt},
    dispatch::Dispatcher,
    settings::Settings,
};

/// Represents the current state of the engine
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
            ctxt: Ctxt::new(RaylibCtxt::new(settings.window), settings),
        }
    }

    /// Performs a game lifecycle step
    fn step(&mut self) {
        // 0. Perform user's update function
        self.game.update(&mut self.ctxt);

        // 1. Preparing dispatcher
        let mut dispatcher = Dispatcher::new(&mut self.ctxt);

        // 2. Collecting commands for dispatch
        dispatcher.collect();

        // 3. Dispatching commands
        dispatcher.dispatch();
    }

    /// Starts the game loop
    pub fn start_game(&mut self) {
        self.game.start(&mut self.ctxt);
        while !self.ctxt.raylib.handle.window_should_close() {
            self.ctxt.clock.begin();
            self.step();
            self.ctxt.clock.end();
        }
    }
}

/// Defines the game lifecycle.
pub trait Game {
    /// Called once when the game starts.
    fn start(&mut self, ctxt: &mut Ctxt);

    /// Called once per frame.
    fn update(&mut self, ctxt: &mut Ctxt);
}
