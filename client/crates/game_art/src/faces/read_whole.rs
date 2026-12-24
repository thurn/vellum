//! The faces the client asks for at full size (`FaceList::read_whole`).

use kit_ui::input::FaceId;

/// The most faces the stack and the hands ask for at full size (`FaceList::read_whole`). The
/// full-size array holds 16 layers, and the rest stay free for the cards being read otherwise:
/// the card under the pointer, the inspector and a prompt's cards.
pub const READ_WHOLE: usize = 10;

/// The faces `FaceList::read_whole` lists, in a fixed array so that listing them allocates
/// nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadWhole {
    pub(super) faces: [FaceId; READ_WHOLE + 1],
    pub(super) len: usize,
}

impl ReadWhole {
    /// The faces, the card back first.
    #[must_use]
    pub fn faces(&self) -> &[FaceId] {
        &self.faces[..self.len]
    }
}
