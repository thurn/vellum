// Generated from the card store by `just card header`: notes go below the end marker.
//! Aberrant Return {4}{B}{B}
//! Sorcery
//!
//! Put one, two, or three target creature cards from graveyards onto the battlefield under your
//! control. Each of them enters with an additional -1/-1 counter on it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::AberrantReturn
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::one(TargetKind::GraveyardCard, Filter::Types(Types::CREATURE)).range(1, 3),
        )
        .effect(&put_onto_battlefield(&PutOnto {
            objects: target(),
            under: Some(you()),
            tapped: false,
            linked: false,
            attacking: None,
            counters: &[(CounterKind::MinusOne, Amount::Fixed(1))],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
