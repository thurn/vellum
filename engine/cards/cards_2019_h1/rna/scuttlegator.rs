// Generated from the card store by `just card header`: notes go below the end marker.
//! Scuttlegator {4}{G/U}{G/U}
//! Creature — Crab Turtle Crocodile, 6/6
//!
//! Defender
//! {6}{G/U}{G/U}: Adapt 3. (If this creature has no +1/+1 counters on it, put three +1/+1 counters
//! on it.)
//! As long as this creature has a +1/+1 counter on it, it can attack as though it didn't have
//! defender.
// End of the generated card header.
// Provisional (unread abebd8068b74, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Scuttlegator
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{G/U}{G/U}{6}"))).effect(&Effect::Adapt(3)),
        Ability::rule_change(&attack_despite_defender(Objects::This)).only_if(&Condition::Is(
            Objects::This,
            with_counter(CounterKind::PlusOne),
        )),
    ])
    .card();
