// Generated from the card store by `just card header`: notes go below the end marker.
//! Cavern Whisperer {4}{B}
//! Creature — Nightmare, 4/4
//!
//! Mutate {3}{B} (If you cast this spell for its mutate cost, put it over or under target non-Human
//! creature you own. They mutate into the creature on top plus all abilities from under it.)
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Whenever this creature mutates, each opponent discards a card.
// End of the generated card header.
// Provisional (unread 0f84f427a338, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CavernWhisperer
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::MUTATES).effect(&discard(each_opponent(), 1)),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Owned(&Players::You),
            ])))
            .effect(&Effect::Mutate(target())),
    ])
    .casting(&[CastingOption::mutate(mana("{3}{B}"), 1)])
    .card();
