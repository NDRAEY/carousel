use raylib::{
    error::{InvalidImageError, LoadSoundError, LoadTextureError},
    texture::Texture2D,
};
use std::io;

use crate::core::{animation::Animation, audio::Audio};

/// Defines a texture asset identifier
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TextureId(pub usize);

/// Defines an audio asset identifier
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AudioId(pub usize);

/// Defines an animation asset identifier
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AnimationId(pub usize);

/// Defines a texture error
#[derive(Debug)]
pub enum TextureError {
    IO(io::Error),
    InvalidImage(InvalidImageError),
    TextureLoad(LoadTextureError),
}

/// Defines an audio error
#[derive(Debug)]
pub enum AudioError {
    IO(io::Error),
    SoundLoad(LoadSoundError),
}

/// Defines an asset error
#[derive(Debug)]
pub enum AssetError {
    NoAssetFound(usize),
}

/// Defines an assets storage and manager
///
/// # Lifetimes
/// 'a: engine state lifetime
pub struct AssetsCtxt {
    /// Textures cache
    textures: Vec<Texture2D>,

    /// Audios cache
    audios: Vec<Audio>,

    /// Animations cache
    animations: Vec<Animation>,
}

/// Assets context implementation
impl AssetsCtxt {
    /// Creates a new assets context
    pub(crate) fn new() -> Self {
        Self {
            textures: Vec::new(),
            audios: Vec::new(),
            animations: Vec::new(),
        }
    }

    /// Inserts a new texture and returns texture id
    pub(crate) fn insert_texture(&mut self, texture: Texture2D) -> TextureId {
        let id = self.textures.len();
        self.textures.insert(id, texture);
        TextureId(id)
    }

    /// Returns a texture by identifier
    pub(crate) fn get_texture(&self, id: TextureId) -> Result<&Texture2D, AssetError> {
        match self.textures.get(id.0) {
            Some(texture) => Ok(texture),
            None => Err(AssetError::NoAssetFound(id.0)),
        }
    }

    /// Inserts a new audio and returns audio id
    pub(crate) fn insert_audio(&mut self, audio: Audio) -> AudioId {
        let id = self.audios.len();
        self.audios.insert(id, audio);
        AudioId(id)
    }

    /// Returns an audio by identifier
    pub(crate) fn get_audio(&self, id: AudioId) -> Result<&Audio, AssetError> {
        match self.audios.get(id.0) {
            Some(audio) => Ok(audio),
            None => Err(AssetError::NoAssetFound(id.0)),
        }
    }

    /// Inserts a new animation and returns animation id
    pub(crate) fn insert_animation(&mut self, animation: Animation) -> AnimationId {
        let id = self.animations.len();
        self.animations.insert(id, animation);
        AnimationId(id)
    }

    /// Returns an animation by identifier
    pub(crate) fn get_animation(&self, id: AnimationId) -> Result<&Animation, AssetError> {
        match self.animations.get(id.0) {
            Some(animation) => Ok(animation),
            None => Err(AssetError::NoAssetFound(id.0)),
        }
    }
}
