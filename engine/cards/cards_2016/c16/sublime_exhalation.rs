// Generated from the card store by `just card header`: notes go below the end marker.
//! Sublime Exhalation {6}{W}
//! Sorcery
//!
//! Undaunted (This spell costs {1} less to cast for each opponent.)
//! Destroy all creatures.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SublimeExhalation
    .abilities(&[
        Ability::undaunted(),
        Ability::spell().effect(&destroy(permanents(Filter::Types(Types::CREATURE)))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SUBLIME: &str = Card::SublimeExhalation;
    const PLAINS: &str = Card::Plains;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Sublime Exhalation counts no discount for an opponent who has left")
                .seats(3)
                .life(P2, 0)
                .battlefield(P0, &[PLAINS; 7])
                .hand(P0, &[SUBLIME])
                .actions(&[ME.casts(SUBLIME), ME.tapped(PLAINS, 6), Resolve]),
        ];
}
