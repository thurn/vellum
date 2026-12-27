// Generated from the card store by `just card header`: notes go below the end marker.
//! Hand of Emrakul {9}
//! Creature — Eldrazi, 7/7
//!
//! You may sacrifice four Eldrazi Spawn rather than pay this spell's mana cost.
//! Annihilator 1 (Whenever this creature attacks, defending player sacrifices a permanent of their
//! choice.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HandOfEmrakul
    .casting(&[CastingOption::alternative(
        ManaCost::NONE,
        &[CostPart::sacrifice_n(
            Filter::All(&[
                Filter::Subtype(Subtype::Eldrazi),
                Filter::Subtype(Subtype::Spawn),
            ]),
            4,
        )],
    )])
    .abilities(&[Ability::annihilator(1)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
