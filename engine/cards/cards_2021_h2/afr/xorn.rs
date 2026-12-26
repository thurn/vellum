// Generated from the card store by `just card header`: notes go below the end marker.
//! Xorn {2}{R}
//! Creature — Elemental, 3/2
//!
//! If you would create one or more Treasure tokens, instead create those tokens plus an additional
//! Treasure token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::Xorn
    .abilities(&[Ability::replacing(&Replacement::plus_token_to_subtype(
        Players::You,
        Subtype::Treasure,
        &TREASURE,
    ))])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const XORN: &str = Card::Xorn;
    const RICH: &str = Card::StrikeItRich;
    const TREASURE_TOKEN: &str = "Treasure Token";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Two Xorns each add a Treasure to yours")
            .interaction(&[RICH])
            .battlefield(P0, &[XORN, XORN, Card::Mountain])
            .hand(P0, &[RICH])
            .actions(&[ME.casts(RICH), Resolve, ME.controls(TREASURE_TOKEN, 3)]),
        Scenario::new("Xorn adds nothing to an opponent's Treasure")
            .interaction(&[RICH])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[XORN])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[RICH])
            .actions(&[THEM.casts(RICH), Resolve, THEM.controls(TREASURE_TOKEN, 1)]),
    ];
}
