//! Supporting types and helpers for [`ChoiceEffect`](super::ChoiceEffect).

use super::ChoiceEffect;
use crate::effect::{Amount, Objects, Players, Revealed};
use crate::filter::Filter;

impl ChoiceEffect {
    /// The most piles a [`ChoiceEffect::SeparatePermanentsRandom`] separates permanents into.
    pub const MOST_PILES: usize = 3;

    /// Whether each player chooses a number that no other player learns until all have chosen.
    #[must_use]
    pub const fn asks_secret_numbers(&self) -> bool {
        matches!(
            self,
            ChoiceEffect::EachPlayerSecretlyChoosesNumber
                | ChoiceEffect::EachPlayerRevealsSecretNumber
                | ChoiceEffect::OpponentsBidForExiled { .. }
        )
    }
}

/// Where a player's number stands among those that the players revealed
/// ([`Players::WithNumber`]), or which of several words was chosen by or for them. When all the numbers are equal,
/// that number is both the highest and the lowest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NumberRank {
    /// "Each player who chose that number", after "the highest number".
    Highest,
    /// "Each player who didn't choose the lowest number".
    NotLowest,
    /// "Each opponent who chose [the first word]", among the instructions that follow a
    /// [`ChoiceEffect::SecretBinary`].
    ChoseFirst,
    /// "Each player who chose [the option at this place]", "each friend", "each opponent who
    /// doesn't": those with this answer to the last [`ChoiceEffect::CollectOptions`] of the
    /// resolution, for the rest of it. Nobody before one.
    Chose(u8),
    /// "Each opponent who chose [the second word]", among the instructions that follow a
    /// [`ChoiceEffect::SplitOpponents`].
    ChoseSecond,
}

/// The parts of a [`ChoiceEffect::RevealUntilCapped`].
#[derive(Clone, Copy, Debug)]
pub struct RevealCapped {
    pub player: Players,
    pub filter: Filter,
    /// The most cards revealed, read as the instruction applies (see CR 608.2h).
    pub cards: Amount,
    pub then: &'static Revealed,
}

/// How [`ChoiceEffect::RevealUntilMatches`] selects cards from the revealed set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RevealSelection {
    /// Put every matching card onto the battlefield.
    AllMatches,
    /// Put any number of matching cards onto the battlefield.
    AnyMatches,
    /// For each color among these objects, optionally exile a card of that color from the
    /// entire revealed set, once per color and never the same card twice.
    OnePerColor(&'static Objects),
}
