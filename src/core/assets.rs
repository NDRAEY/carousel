use raylib::{
    error::{InvalidImageError, LoadTextureError},
    texture::Texture2D,
};
use std::io;

/// Defines a texture asset identifier
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TextureId(pub usize);

/// Defines a texture error
#[derive(Debug)]
pub enum TextureError {
    IO(io::Error),
    InvalidImage(InvalidImageError),
    TextureLoad(LoadTextureError),
}

/// Defines an asset error
#[derive(Debug)]
pub enum AssetError {
    NoAssetFound(usize),
}

/// Defines an assets storage and manager
pub struct AssetsCtxt {
    /// Textures cache
    textures: Vec<Texture2D>,
}

/// Assets context implementation
impl AssetsCtxt {
    /// Creates a new assets context
    pub(crate) fn new() -> Self {
        Self {
            textures: Vec::new(),
        }
    }

    /// Inserts a new texture and returns texture id
    pub(crate) fn insert_texture(&mut self, texture: Texture2D) -> TextureId {
        let id = self.textures.len();
        self.textures.insert(id, texture);
        TextureId(id)
    }

    /// Returns a texture by identifier
    pub(crate) fn get_texture(&self, texture_id: TextureId) -> Result<&Texture2D, AssetError> {
        match self.textures.get(texture_id.0) {
            Some(texture) => Ok(texture),
            None => Err(AssetError::NoAssetFound(texture_id.0)),
        }
    }
}
