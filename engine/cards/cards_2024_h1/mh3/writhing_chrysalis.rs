// Generated from the card store by `just card header`: notes go below the end marker.
//! Writhing Chrysalis {2}{R}{G}
//! Creature — Eldrazi Drone, 2/3
//!
//! Devoid (This card has no color.)
//! When you cast this spell, create two 0/1 colorless Eldrazi Spawn creature tokens with "Sacrifice
//! this token: Add {C}."
//! Reach
//! Whenever you sacrifice another Eldrazi, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SPAWN;

const ANOTHER_ELDRAZI: Trigger = Trigger::sacrifices(
    Players::You,
    vellum_card::Subject::Another(Filter::Subtype(Subtype::Eldrazi)),
);

pub static CARD: CardDef = Printed::WrithingChrysalis
    .keywords(Keywords::DEVOID.union(Keywords::REACH))
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&create_tokens(you(), &ELDRAZI_SPAWN, 2)),
        Ability::triggered(&ANOTHER_ELDRAZI)
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card()
    .creating(&[&ELDRAZI_SPAWN]);
