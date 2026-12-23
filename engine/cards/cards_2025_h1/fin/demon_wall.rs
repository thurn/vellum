// Generated from the card store by `just card header`: notes go below the end marker.
//! Demon Wall {1}{B}
//! Artifact Creature — Demon Wall, 3/3
//!
//! Defender
//! Menace (This creature can't be blocked except by two or more creatures.)
//! As long as this creature has a counter on it, it can attack as though it didn't have defender.
//! {5}{B}: Put two +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemonWall
    .keywords(Keywords::DEFENDER.union(Keywords::MENACE))
    .abilities(&[
        Ability::rule_change(&attack_despite_defender(Objects::This))
            .only_if(&Condition::Is(Objects::This, with_any_counter())),
        Ability::activated(Cost::mana(mana("{5}{B}"))).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            2,
        )),
    ])
    .card();
