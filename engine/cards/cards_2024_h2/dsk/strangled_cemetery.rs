// Generated from the card store by `just card header`: notes go below the end marker.
//! Strangled Cemetery
//! Land
//!
//! This land enters tapped unless a player has 13 or less life.
//! {T}: Add {B} or {G}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrangledCemetery
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED).only_if(&Condition::Not(
            &Condition::Compare(
                Amount::Fewest(Players::EachPlayer, &Amount::Life(Players::You)),
                Comparison::AtMost,
                Amount::Fixed(13),
            ),
        )),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0100,
            amount: 1,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
