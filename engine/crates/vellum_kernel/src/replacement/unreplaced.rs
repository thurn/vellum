//! Why a replacement effect of a card definition is refused.
//!
//! Implements: none. Names the part of the definition that no code reads.

/// Why the engine cannot apply a replacement effect: the part of it no code reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unreplaced {
    /// The rules have no code for this rewrite of this event.
    Rewrite,
    /// A draw is replaced by a Rust body, which the rules cannot run in place of a draw.
    Instead,
    /// Players are read for other than "you", "each opponent" and "each player": a static
    /// ability has no targets, and nothing before it to name one.
    Players,
}
