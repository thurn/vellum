//! Cumulative upkeep paid with an action ([CR 702.24a]).
//!
//! [CR 702.24a]: https://yawgatog.com/resources/magic-rules/#R70224a

use crate::effect::{Effect, Objects};

/// What is done for each age counter, and how many times it can be ([CR 702.24a]).
///
/// [CR 702.24a]: https://yawgatog.com/resources/magic-rules/#R70224a
#[derive(Clone, Copy, Debug)]
pub struct UpkeepAction {
    pub each: &'static Effect,
    pub limit: UpkeepLimit,
}

/// How many times a cumulative upkeep action can be paid before the player is asked.
#[derive(Clone, Copy, Debug)]
pub enum UpkeepLimit {
    /// As often as asked: adding mana, gaining life, flipping a coin.
    None,
    /// As often as asked while one of these exists: a creature an opponent controls.
    AnyOf(Objects),
    /// Once for each of these: a land you don't control.
    OnceEach(Objects),
    /// Once for every `n` cards of each graveyard, each time from one graveyard.
    CardsOfOneGraveyard(u8),
}
