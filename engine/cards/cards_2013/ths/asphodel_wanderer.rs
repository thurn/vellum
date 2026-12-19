// Generated from the card store by `just card header`: notes go below the end marker.
//! Asphodel Wanderer {B}
//! Creature — Skeleton Soldier, 1/1
//!
//! {2}{B}: Regenerate this creature.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AsphodelWanderer
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{B}"))).effect(&regenerate(this()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WANDERER: &str = Card::AsphodelWanderer;

    pub const SCENARIOS: &[Scenario] = &[
        // The shield it makes is its own: Get Lost then taps it in place of destroying it.
        Scenario::new("Asphodel Wanderer regenerates from Get Lost")
            .interaction(&[Card::GetLost])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, WANDERER])
            .battlefield(P1, &[Card::Plains, Card::Plains])
            .hand(P1, &[Card::GetLost])
            .library(P0, &[Card::Island])
            .library(P1, &[Card::Island])
            .actions(&[
                ME.activates(WANDERER, 0),
                Resolve,
                ME.passes(),
                THEM.casts(Card::GetLost),
                ME.controls(WANDERER, 1),
                ME.tapped(WANDERER, 1),
            ]),
    ];
}
