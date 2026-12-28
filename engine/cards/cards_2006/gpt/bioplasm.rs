// Generated from the card store by `just card header`: notes go below the end marker.
//! Bioplasm {3}{G}{G}
//! Creature — Ooze, 4/4
//!
//! Whenever this creature attacks, exile the top card of your library. If it's a creature card,
//! this creature gets +X/+Y until end of turn, where X is the exiled creature card's power and Y is
//! its toughness.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Bioplasm
    .abilities(&[Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
        exile(top_of_library(&Players::You, 1)),
        if_then(
            Condition::CardIs(those(), creature()),
            &modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::Power(those()),
                    &Amount::Toughness(those()),
                )],
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
