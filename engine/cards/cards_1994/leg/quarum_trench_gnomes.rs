// Generated from the card store by `just card header`: notes go below the end marker.
//! Quarum Trench Gnomes {3}{R}
//! Creature — Gnome, 1/1
//!
//! {T}: If target Plains is tapped for mana, it produces colorless mana instead of white mana.
//! (This effect lasts indefinitely.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If target Plains is tapped for mana, it produces colorless mana instead of white mana."
static FADED: ManaChange = ManaChange::ColorlessOf {
    permanents: target(),
    color: ManaColor::White,
};

pub static CARD: CardDef = Printed::QuarumTrenchGnomes
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::permanent(Filter::Subtype(Subtype::Plains)))
        .effect(&change_mana(&FADED, Duration::Indefinite))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
