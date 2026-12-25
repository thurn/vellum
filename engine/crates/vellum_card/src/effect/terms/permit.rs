//! What a permission to cast makes the card it is about ([`super::CastTerms`]).

use crate::effect::CastTerms;

/// What a permission to cast makes the exiled card it is about: nothing more, plotted, foretold
/// or warped. A card is one of these only while such a permission is on it.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PermitStatus {
    #[default]
    None,
    /// A plotted card ([CR 702.170d](https://yawgatog.com/resources/magic-rules/#R702170d)):
    /// "A plotted card's owner may cast it from exile without paying its mana cost during their
    /// main phase while the stack is empty during any turn after the turn in which it became
    /// plotted."
    Plotted,
    /// A foretold card ([CR 702.143a](https://yawgatog.com/resources/magic-rules/#R702143a)):
    /// "They may cast that card after the current turn has ended by paying any foretell cost it
    /// has rather than paying that spell's mana cost."
    Foretold,
    /// A card its player may use only while they meet the granting card's condition
    /// ([`CastTerms::only_if`]). Only a permission in the game has it: the terms a card
    /// writes leave the status [`PermitStatus::None`].
    Conditional,
    /// A warped card ([CR 702.185b](https://yawgatog.com/resources/magic-rules/#R702185b)): "A
    /// warped card in exile is one that was exiled by the delayed triggered ability created by
    /// a warp ability." The permission that ability starts makes it one, so the two end
    /// together as the card leaves exile.
    Warped,
    /// A card in a graveyard that an effect gave harmonize, its cost the card's mana cost
    /// ([`crate::Effect::GainGraveyardCast`]). The permission lets its player cast the card for
    /// that cost and in no other way, so nothing else that reads permissions to cast finds it.
    Harmonized,
}

impl CastTerms {
    /// The most spells [`CastTerms::max_casts`] can say.
    pub const MOST_CASTS: u8 = 15;

    /// These terms, for one spell from among all the cards, as Chandra, Hope's Beacon says "you
    /// may cast an instant or sorcery spell from among those exiled cards". Once a spell is cast
    /// under one of the permissions, the others that the same instruction gave end (see
    /// [CR 601.3]): "A player can begin to cast a spell only if a rule or effect allows that
    /// player to cast it".
    ///
    /// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
    #[must_use]
    pub const fn once(self) -> CastTerms {
        CastTerms {
            max_casts: Some(1),
            ..self
        }
    }
}
