// Generated from the card store by `just card header`: notes go below the end marker.
//! Sulfuric Vortex {1}{R}{R}
//! Enchantment
//!
//! At the beginning of each player's upkeep, this enchantment deals 2 damage to that player.
//! If a player would gain life, that player gains no life instead.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SulfuricVortex
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .effect(&deal_damage_to(that_player(), 2)),
        Ability::replacing(&Replacement::gains_no_life(Players::EachPlayer)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Revitalize: "You gain 3 life. Draw a card."
        Scenario::new("A player gains no life and is dealt 2 damage in their upkeep")
            .interaction(&[Card::Revitalize])
            .battlefield(P0, &[Card::SulfuricVortex, Card::Plains, Card::Plains])
            .hand(P0, &[Card::Revitalize])
            .library(P0, &[Card::Island; 3])
            .actions(&[
                ME.casts(Card::Revitalize),
                Resolve,
                ME.life(20),
                ME.has_cards(Zone::Hand, 1),
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                THEM.life(18),
                ME.life(20),
            ]),
    ];
}
