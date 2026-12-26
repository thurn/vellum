// Generated from the card store by `just card header`: notes go below the end marker.
//! Insatiable Hemophage {3}{B}
//! Creature — Nightmare, 3/3
//!
//! Mutate {2}{B} (If you cast this spell for its mutate cost, put it over or under target non-Human
//! creature you own. They mutate into the creature on top plus all abilities from under it.)
//! Deathtouch
//! Whenever this creature mutates, each opponent loses X life and you gain X life, where X is the
//! number of times this creature has mutated.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The number of times this creature has mutated.
const MUTATIONS: Amount = Amount::TimesMutated(Objects::This);

pub static CARD: CardDef = Printed::InsatiableHemophage
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::MUTATES)
            .where_x()
            .effect(&sequence(&[
                Effect::LoseLife {
                    player: each_opponent(),
                    amount: MUTATIONS,
                },
                Effect::GainLife {
                    player: you(),
                    amount: MUTATIONS,
                },
            ])),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Owned(&Players::You),
            ])))
            .effect(&Effect::Mutate(target())),
    ])
    .casting(&[CastingOption::mutate(mana("{2}{B}"), 1)])
    .card();
