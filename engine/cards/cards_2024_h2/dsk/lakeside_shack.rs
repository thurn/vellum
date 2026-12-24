// Generated from the card store by `just card header`: notes go below the end marker.
//! Lakeside Shack
//! Land
//!
//! This land enters tapped unless a player has 13 or less life.
//! {T}: Add {G} or {U}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LakesideShack
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED).only_if(&Condition::Not(
            &Condition::Compare(
                Amount::Fewest(Players::EachPlayer, &Amount::Life(Players::You)),
                Comparison::AtMost,
                Amount::Fixed(13),
            ),
        )),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0010,
            amount: 1,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
