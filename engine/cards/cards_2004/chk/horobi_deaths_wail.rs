// Generated from the card store by `just card header`: notes go below the end marker.
//! Horobi, Death's Wail {2}{B}{B}
//! Legendary Creature — Spirit, 4/4
//!
//! Flying
//! Whenever a creature becomes the target of a spell or ability, destroy that creature.
// End of the generated card header.
// Provisional (unread 21e3069a14e2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HorobiDeathsWail
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::BecomesTarget,
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&destroy(that_card()))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
