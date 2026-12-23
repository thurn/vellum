//! [`Departure`]: which move a replacement by exile applies to.

/// Which move off the battlefield [`crate::Effect::ExiledInstead`] replaces with exile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Departure {
    /// "If [it] would die this turn": a move from the battlefield to a graveyard, until end of
    /// turn.
    Dying,
    /// "If [it] would leave the battlefield": every move from the battlefield, for as long as
    /// the permanent stays there.
    Leaving,
}
