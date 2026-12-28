//! An ability an effect gives cards that are not permanents ([`CardGrant`]).

use crate::effect::{Effect, KeywordEffect, Objects};
use crate::index::GrantIx;

/// "Target creature card in your graveyard gains embalm until end of turn"
/// ([`Effect::GrantCardAbility`]): the cards, and the ability each gains, one of the face's
/// [`crate::Face::grants`]. That is an activated ability that works in the graveyard, such as
/// [`crate::Ability::embalm_for_its_mana_cost`]. The effect applies to no other object
/// ([CR 611.2c]): "the set of objects it affects is determined when that continuous effect
/// begins. After that point, the set won't change." So it ends as the card changes zones (see
/// CR 400.7), or as the turn ends. Cursecloth Wrappings has it.
///
/// Cards in exile gain a triggered or an activated ability in the same way, for as long as they stay there
/// ([`KeywordEffect::GainInExile`]).
///
/// [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CardGrant {
    pub cards: Objects,
    pub grant: GrantIx,
}

/// [`Effect::GrantCardAbility`]: "[cards] gain [the face's `index`th granted ability] until end
/// of turn".
pub const fn grant_card_ability(cards: Objects, index: u8) -> Effect {
    Effect::GrantCardAbility(CardGrant {
        cards,
        grant: GrantIx::new(index),
    })
}

/// [`KeywordEffect::GainInExile`]: the grant of the face's `index`th granted ability to `cards` in
/// exile, for as long as each stays there.
pub const fn gain_in_exile(cards: Objects, index: u8) -> KeywordEffect {
    KeywordEffect::GainInExile(CardGrant {
        cards,
        grant: GrantIx::new(index),
    })
}

/// [`KeywordEffect::GrantSpellAbility`]: "[spells] gain [the face's `index`th granted ability]",
/// which continues to apply to the permanent each spell becomes (see [CR 400.7a]).
///
/// [CR 400.7a]: https://yawgatog.com/resources/magic-rules/#R4007a
pub const fn grant_spell_ability(cards: Objects, index: u8) -> KeywordEffect {
    KeywordEffect::GrantSpellAbility(CardGrant {
        cards,
        grant: GrantIx::new(index),
    })
}
