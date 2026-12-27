// Generated from the card store by `just card header`: notes go below the end marker.
//! Merfolk Spy {U}
//! Creature — Merfolk Rogue, 1/1
//!
//! Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
//! Whenever this creature deals combat damage to a player, that player reveals a card at random
//! from their hand.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerfolkSpy
    .keywords(Keywords::ISLANDWALK)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            choose_at_random(hand_of(&that_player())),
            reveal(those()),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPY: &str = Card::MerfolkSpy;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Combat damage reveals the only card in the damaged player's hand, which stays there",
    )
    .battlefield(P0, &[SPY])
    .battlefield(P1, &[Card::Island])
    .hand(P1, &[Card::Plains])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(SPY),
        advance_to(1, TurnStep::CombatDamage),
        Resolve,
        THEM.life(19),
        THEM.has(Zone::Hand, Card::Plains, 1),
    ])];
}
