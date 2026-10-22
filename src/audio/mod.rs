//! This module defines engine's audio system

pub mod ctxt;
use std::sync::Arc;

/// Defines a decoded audio
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Audio(pub Arc<Vec<u8>>);

/// As bytes impl
impl AsRef<[u8]> for Audio {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}
