// Generated from the card store by `just card header`: notes go below the end marker.
//! Marcus, Mutant Mayor {3}{G}{U}
//! Legendary Creature — Mutant Advisor, 4/4
//!
//! Vigilance, trample
//! Whenever a creature you control deals combat damage to a player, draw a card if that creature
//! has a +1/+1 counter on it. If it doesn't, put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarcusMutantMayor
    .keywords(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(&Trigger::deals_damage_to(
        vellum_card::Subject::A(creature_you_control()),
        Players::EachPlayer,
        true,
    ))
    .effect(&if_else(
        Condition::Is(Objects::TriggeredOn, with_counter(CounterKind::PlusOne)),
        &draw(you(), 1),
        &add_counters(Objects::TriggeredOn, CounterKind::PlusOne, 1),
    ))])
    .card();
