//! [`ChoiceEffect::Linked`](super::ChoiceEffect::Linked): choices that move cards and then act
//! on what moved.

use super::Players;
use crate::Zone;
use crate::filter::Filter;

/// A [`ChoiceEffect::Linked`](super::ChoiceEffect::Linked) choice.
#[derive(Clone, Copy, Debug)]
pub enum LinkedChoice {
    /// "Each player shuffles all [`shuffled`] they own into their library. Each player who
    /// shuffled a nontoken one into their library this way reveals cards from the top until
    /// they reveal a [`matching`] card, then puts that card onto the battlefield and the rest
    /// on the bottom in a random order." Collision of Realms.
    ShuffleThenRevealOne {
        shuffled: &'static Filter,
        matching: Filter,
    },
    /// "Choose up to one card of each card type in [`player`]'s [`zone`] and exile them
    /// all": a card with several types may be chosen for any one of them. Grime Gorger.
    ExileByCardType { player: Players, zone: Zone },
}
