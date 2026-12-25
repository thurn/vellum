// Generated from the card store by `just card header`: notes go below the end marker.
//! Chittering Harvester {5}{B}
//! Creature — Nightmare, 4/6
//!
//! Mutate {4}{B} (If you cast this spell for its mutate cost, put it over or under target non-Human
//! creature you own. They mutate into the creature on top plus all abilities from under it.)
//! Whenever this creature mutates, each opponent sacrifices a creature of their choice.
// End of the generated card header.
// Provisional (unread 7dadb5e1a220, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChitteringHarvester
    .abilities(&[
        Ability::triggered(&Trigger::MUTATES).effect(&sacrifice_chosen(
            each_opponent(),
            Filter::Types(Types::CREATURE),
            1,
        )),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Owned(&Players::You),
            ])))
            .effect(&Effect::Mutate(target())),
    ])
    .casting(&[CastingOption::mutate(mana("{4}{B}"), 1)])
    .card();
