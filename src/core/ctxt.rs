use crate::{
    animation::Animation,
    assets::{
        ctxt::AssetsCtxt,
        errors::{AudioError, TextureError},
        id::{AnimationId, AudioId, TextureId},
    },
    audio::{Audio, ctxt::AudioCtxt},
    core::{
        clock::Clock,
        settings::{Settings, StageSettings, WindowSettings},
    },
    input::{key::KeyboardKey, mouse::MouseButton},
    ecs::World,
    physics::ctxt::PhysicsCtxt,
};
use raylib::{
    RaylibHandle, RaylibThread,
    drawing::RaylibDrawHandle,
    texture::{Image, Texture2D},
};
use std::{fs, io, path::PathBuf, sync::Arc};

/// Defines a raylib context that contains
/// all necessary information to communicate with raylib
pub struct RaylibCtxt {
    /// A handle used to communicate with raylib
    pub(crate) handle: RaylibHandle,

    /// A thread of raylib
    pub(crate) thread: RaylibThread,
}

/// Raylib context implementation
impl RaylibCtxt {
    /// Creates new raylib context
    pub(crate) fn new(settings: WindowSettings) -> Self {
        let (handle, thread) = raylib::init()
            .title(settings.title)
            .width(settings.width as i32)
            .height(settings.height as i32)
            .build();
        Self { handle, thread }
    }

    /// Begins drawing process
    pub(crate) fn draw(&mut self) -> RaylibDrawHandle<'_> {
        self.handle.begin_drawing(&self.thread)
    }

    /// Loads a texture from image
    pub(crate) fn load_texture(&mut self, image: Image) -> Result<Texture2D, TextureError> {
        self.handle
            .load_texture_from_image(&self.thread, &image)
            .map_err(|e| TextureError::TextureLoad(e))
    }
}

/// Defines a stage context that contains
/// all information about current stage and it's settings
pub struct StageCtxt {
    /// Current stage settings
    pub settings: StageSettings,
}

/// Stage context implementation
impl StageCtxt {
    /// Creates a new stage context
    pub fn new(settings: StageSettings) -> Self {
        Self { settings }
    }
}

/// Defines an engine context that is passed
/// to user program to communicate with an engine
///
/// # Lifetimes
/// 'a: engine state lifetime
///
pub struct Ctxt {
    /// An `ECS` world
    pub world: World,

    /// An engine clock
    pub clock: Clock,

    /// A raylib context
    pub(crate) raylib: RaylibCtxt,

    /// An audio context
    pub(crate) audio: AudioCtxt,

    /// Assets context
    pub(crate) assets: AssetsCtxt,

    /// Stage context
    pub(crate) stage: StageCtxt,

    /// Physics context
    pub physics: PhysicsCtxt,
}

/// Engine context implementation
impl Ctxt {
    /// Creates a new context
    pub(crate) fn new(settings: Settings) -> Self {
        Self {
            world: World::default(),
            clock: Clock::new(settings.clock),
            raylib: RaylibCtxt::new(settings.window),
            audio: AudioCtxt::new(),
            assets: AssetsCtxt::new(),
            stage: StageCtxt::new(settings.stage),
            physics: PhysicsCtxt::new(settings.physics),
        }
    }

    /// Loads a texture and returns its id
    pub fn texture(&mut self, path: PathBuf) -> Result<TextureId, TextureError> {
        if path.exists() {
            let image = Image::load_image(&path.to_string_lossy())
                .map_err(|e| TextureError::InvalidImage(e))?;
            let texture = self.raylib.load_texture(image)?;
            let id = self.assets.insert_texture(texture);
            Ok(id)
        } else {
            Err(TextureError::IO(io::Error::from(io::ErrorKind::NotFound)))
        }
    }

    /// Loads an audio and returns its id
    pub fn audio(&mut self, path: PathBuf) -> Result<AudioId, AudioError> {
        match fs::read(path) {
            Ok(data) => {
                let audio = Audio(Arc::new(data));
                let id = self.assets.insert_audio(audio);
                Ok(id)
            }
            Err(e) => Err(AudioError::IO(e)),
        }
    }

    /// Creates an animation and returns its id
    pub fn animation(&mut self, frames: Vec<TextureId>) -> AnimationId {
        self.assets.insert_animation(Animation(frames))
    }

    /// Returns true if key is down
    pub fn is_key_down(&mut self, key: KeyboardKey) -> bool {
        self.raylib.handle.is_key_down(key.into())
    }

    /// Returns true if key is pressed
    pub fn is_key_pressed(&mut self, key: KeyboardKey) -> bool {
        self.raylib.handle.is_key_pressed(key.into())
    }

    /// Returns true if key is up
    pub fn is_key_up(&mut self, key: KeyboardKey) -> bool {
        self.raylib.handle.is_key_up(key.into())
    }

    /// Returns whether mouse button is down
    pub fn is_mouse_button_down(&mut self, button: MouseButton) -> bool {
        self.raylib.handle.is_mouse_button_down(button.into())
    }

    /// Returns whether mouse button is up
    pub fn is_mouse_button_up(&mut self, button: MouseButton) -> bool {
        self.raylib.handle.is_mouse_button_up(button.into())
    }

    /// Returns whether mouse button is pressed
    pub fn is_mouse_button_pressed(&mut self, button: MouseButton) -> bool {
        self.raylib.handle.is_mouse_button_pressed(button.into())
    }

    /// Returns whether mouse button is releasee
    pub fn is_mouse_button_released(&mut self, button: MouseButton) -> bool {
        self.raylib.handle.is_mouse_button_released(button.into())
    }

    /// Returns mouse coordinates
    pub fn mouse_position(&mut self) -> (i32, i32) {
        (
            self.raylib.handle.get_mouse_x(),
            self.raylib.handle.get_mouse_y(),
        )
    }
}
