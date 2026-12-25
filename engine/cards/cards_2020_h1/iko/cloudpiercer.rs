// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudpiercer {4}{R}
//! Creature — Dinosaur, 5/4
//!
//! Mutate {3}{R} (If you cast this spell for its mutate cost, put it over or under target non-Human
//! creature you own. They mutate into the creature on top plus all abilities from under it.)
//! Reach
//! Whenever this creature mutates, you may discard a card. If you do, draw a card.
// End of the generated card header.
// Provisional (unread ffc45ab2dfa9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cloudpiercer
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::MUTATES).effect(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &draw(you(), 1)),
        ])),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Owned(&Players::You),
            ])))
            .effect(&Effect::Mutate(target())),
    ])
    .casting(&[CastingOption::mutate(mana("{3}{R}"), 1)])
    .card();
