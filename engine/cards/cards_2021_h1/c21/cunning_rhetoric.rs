// Generated from the card store by `just card header`: notes go below the end marker.
//! Cunning Rhetoric {2}{B}
//! Enchantment
//!
//! Whenever an opponent attacks you and/or one or more planeswalkers you control, exile the top
//! card of that player's library. You may play that card for as long as it remains exiled, and you
//! may spend mana as though it were mana of any color to cast it.
// End of the generated card header.

use crate::prelude::*;

static ATTACKS_YOU_OR_YOURS: Trigger = Trigger::attack_with(
    Players::EachOpponent,
    Filter::AttackingYouOrYourPlaneswalkers,
    Declared::ANY,
);

pub static CARD: CardDef = Printed::CunningRhetoric
    .abilities(&[
        Ability::triggered(&ATTACKS_YOU_OR_YOURS).effect(&sequence(&[
            exile(top_of_library(&Players::ThatPlayer, 1)),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.played().any_color(),
            ),
        ])),
    ])
    .card();
