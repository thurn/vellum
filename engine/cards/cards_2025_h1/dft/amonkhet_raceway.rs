// Generated from the card store by `just card header`: notes go below the end marker.
//! Amonkhet Raceway
//! Land
//!
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! {T}: Add {C}.
//! Max speed — {T}: Target creature gains haste until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmonkhetRaceway
    .abilities(&[
        Ability::start_your_engines(),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::max_speed(
            Ability::activated(Cost::TAP)
                .target(&TargetSpec::creature())
                .effect(&modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                )),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
