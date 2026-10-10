use rodio::{DeviceSinkBuilder, MixerDeviceSink, Player};
use std::{io::Cursor, sync::Arc};

/// Defines a decoded audio
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Audio(pub Arc<Vec<u8>>);

/// As bytes impl
impl AsRef<[u8]> for Audio {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

/// Defines a single command for audio context
#[derive(Clone, Debug)]
pub enum AudioCommand {
    /// Plays an audio
    Play(Audio),

    /// Cleans all the players
    Clean,
}

/// Defines an audio context that manages all the stage audio
pub struct AudioCtxt {
    /// An audio sink
    sink: MixerDeviceSink,

    /// Current players
    players: Vec<Player>,
}

/// Audio context implementation
impl AudioCtxt {
    /// Creates new audio context
    pub fn new() -> Self {
        Self {
            sink: DeviceSinkBuilder::open_default_sink()
                .expect("failed to open default audio sink"),
            players: Vec::new(),
        }
    }

    /// Plays an audio
    fn play(&mut self, audio: Audio) {
        self.players.push(
            rodio::play(self.sink.mixer(), Cursor::new(audio)).expect("failed to play an audio"),
        )
    }

    /// Cleans all finished players
    fn clean(&mut self) {
        // self.players.retain(|p| !p.empty());
    }

    /// Performs a single command
    fn perform_command(&mut self, command: AudioCommand) {
        match command {
            AudioCommand::Play(audio) => self.play(audio),
            AudioCommand::Clean => self.clean(),
        }
    }

    /// Performs all the passed audio commands
    pub fn perform(&mut self, queue: Vec<AudioCommand>) {
        for command in queue {
            self.perform_command(command)
        }
    }
}
