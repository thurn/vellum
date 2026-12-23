//! [`GraveyardKeyword`]: the keywords a resolving effect gives a card in a graveyard so that it
//! can be cast from there.

/// A keyword that lets its card be cast from its owner's graveyard, given to a card with a cost
/// equal to the card's mana cost ([`crate::Effect::GainGraveyardCast`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GraveyardKeyword {
    /// Flashback ([CR 702.34a]): "'Flashback [cost]' means 'You may cast this card from your
    /// graveyard if the resulting spell is an instant or sorcery spell by paying [cost] rather
    /// than paying its mana cost' and 'If the flashback cost was paid, exile this card instead
    /// of putting it anywhere else any time it would leave the stack.'" Snapcaster Mage.
    ///
    /// [CR 702.34a]: https://yawgatog.com/resources/magic-rules/#R70234a
    Flashback,
    /// Harmonize ([`crate::ReducingKeyword::Harmonize`]): the caster may also tap an untapped
    /// creature they control, whose power reduces the cost. Songcrafter Mage.
    Harmonize,
}

impl GraveyardKeyword {
    /// The keyword as the rules text of a card that gives it says it.
    pub const fn name(self) -> &'static str {
        match self {
            GraveyardKeyword::Flashback => "flashback",
            GraveyardKeyword::Harmonize => "harmonize",
        }
    }
}
