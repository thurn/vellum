// Generated from the card store by `just card header`: notes go below the end marker.
//! Belle of the Brawl {2}{B}
//! Creature — Human Knight, 3/2
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Whenever this creature attacks, other Knights you control get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BelleOfTheBrawl
    .keywords(Keywords::MENACE)
    .abilities(&[whenever_attacks(&modify(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Knight),
            Filter::Whose(&Players::You),
        ]))),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
