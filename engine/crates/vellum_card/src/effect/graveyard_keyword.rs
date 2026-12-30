//! [`GraveyardKeyword`]: the keywords a resolving effect gives a card in a graveyard so that it
//! can be cast from there.

use crate::continuous::FlashbackCost;

/// A keyword that lets its card be cast from its owner's graveyard, given to a card with the cost
/// it says: the card's mana cost, or for flashback a cost of its own
/// ([`crate::Effect::GainGraveyardCast`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GraveyardKeyword {
    /// Flashback ([CR 702.34a]): "'Flashback [cost]' means 'You may cast this card from your
    /// graveyard if the resulting spell is an instant or sorcery spell by paying [cost] rather
    /// than paying its mana cost' and 'If the flashback cost was paid, exile this card instead
    /// of putting it anywhere else any time it would leave the stack.'" The cost is the card's
    /// mana cost, as Snapcaster Mage gives it, or generic mana, as Archmage's Newt's
    /// "flashback {0}" is, or a cost with colored mana, as The Fugitive Doctor's "flashback
    /// {2}{R}{G}" is.
    ///
    /// [CR 702.34a]: https://yawgatog.com/resources/magic-rules/#R70234a
    Flashback(FlashbackCost),
    /// Harmonize ([`crate::ReducingKeyword::Harmonize`]): the caster may also tap an untapped
    /// creature they control, whose power reduces the cost. Songcrafter Mage.
    Harmonize,
}

impl GraveyardKeyword {
    /// The keyword as the rules text of a card that gives it says it.
    pub const fn name(self) -> &'static str {
        match self {
            GraveyardKeyword::Flashback(_) => "flashback",
            GraveyardKeyword::Harmonize => "harmonize",
        }
    }
}
