// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreamtail Heron {4}{U}
//! Creature — Elemental Bird, 3/4
//!
//! Mutate {3}{U} (If you cast this spell for its mutate cost, put it over or under target non-Human
//! creature you own. They mutate into the creature on top plus all abilities from under it.)
//! Flying
//! Whenever this creature mutates, draw a card.
// End of the generated card header.
// Provisional (unread 96cd8f4a0879, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreamtailHeron
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::MUTATES).effect(&draw(you(), 1)),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Owned(&Players::You),
            ])))
            .effect(&Effect::Mutate(target())),
    ])
    .casting(&[CastingOption::mutate(mana("{3}{U}"), 1)])
    .card();
