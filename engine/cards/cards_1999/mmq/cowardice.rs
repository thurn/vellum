// Generated from the card store by `just card header`: notes go below the end marker.
//! Cowardice {3}{U}{U}
//! Enchantment
//!
//! Whenever a creature becomes the target of a spell or ability, return that creature to its
//! owner's hand. (It won't be affected by the spell or ability.)
// End of the generated card header.
// Provisional (unread d491109f11fe, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cowardice
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::BecomesTarget,
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&return_to_hand(that_card()))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
    ])])
    .card();
