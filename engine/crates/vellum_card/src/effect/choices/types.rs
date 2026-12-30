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
                | ChoiceEffect::SecretNumbersKept { .. }
        )
    }
}

/// The two instructions of an effect that lets attackers be blocked from one of two labelled piles
/// ([`ChoiceEffect::LeftRight`]). [`crate::BlockedBy::OnlyMatchingOrInPile`] is the restriction
/// that reads the labels, which last until the combat ends.
#[derive(Clone, Copy, Debug)]
pub enum LeftRight {
    /// "Each defending player divides all [creatures `among` accepts] they control into a
    /// "left" pile and a "right" pile": in turn order, each defending player puts each of theirs
    /// into one of the piles, either of which may be empty (see CR 700.3a and CR 700.3d). A
    /// creature that comes under another player's control is in neither of that player's piles.
    Divide { among: Filter },
    /// "For each [of the attackers], choose "left" or "right"": the ability's controller chooses
    /// a label for each attacker in turn, seeing the piles of the player it attacks, which the
    /// [`LeftRight::Divide`] before it in the same resolution made. The outcome is the attackers.
    LabelAttackers { attackers: Objects },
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
    /// "Each player who received no votes", in what follows a
    /// [`ChoiceEffect::SecretVoteForPlayers`].
    NoVotes,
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
