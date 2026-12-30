//! The two labels of the piles that defending creatures are divided into.

/// The label of a pile, "left" or "right" (see [CR 700.3b]): "Each object in a pile is still an
/// individual object. The pile is not an object."
///
/// [CR 700.3b]: https://yawgatog.com/resources/magic-rules/#R7003b
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PileSide {
    Left,
    Right,
}

impl PileSide {
    /// Both labels, in the order a player is offered them.
    pub const ALL: [PileSide; 2] = [PileSide::Left, PileSide::Right];
}
