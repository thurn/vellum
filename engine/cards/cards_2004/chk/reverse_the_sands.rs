// Generated from the card store by `just card header`: notes go below the end marker.
//! Reverse the Sands {6}{W}{W}
//! Sorcery
//!
//! Redistribute any number of players' life totals. (Each of those players gets one life total
//! back.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReverseTheSands
    .abilities(&[Ability::spell().effect(&Effect::Choice(ChoiceEffect::RedistributeLifeTotals))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SANDS: &str = Card::ReverseTheSands;
    const LANDS: &[&str] = &[Card::Plains; 8];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Reverse the Sands swaps two life totals")
            .battlefield(P0, LANDS)
            .hand(P0, &[SANDS])
            .life(P0, 5)
            .life(P1, 15)
            .actions(&[
                ME.casts(SANDS),
                Resolve,
                ME.chooses_player(THEM),
                ME.life(15),
                THEM.life(5),
            ]),
        Scenario::new("Reverse the Sands may leave the life totals as they are")
            .battlefield(P0, LANDS)
            .hand(P0, &[SANDS])
            .life(P0, 5)
            .life(P1, 15)
            .actions(&[
                ME.casts(SANDS),
                Resolve,
                ME.chooses_player(ME),
                ME.life(5),
                THEM.life(15),
            ]),
    ];
}
