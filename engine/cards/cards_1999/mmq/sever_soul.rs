// Generated from the card store by `just card header`: notes go below the end marker.
//! Sever Soul {3}{B}{B}
//! Sorcery
//!
//! Destroy target nonblack creature. It can't be regenerated. You gain life equal to its toughness.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SeverSoul
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ]),
        ))
        .effect(&sequence(&[
            destroy_without_regeneration(target()),
            Effect::GainLife {
                player: you(),
                amount: Amount::Toughness(Objects::Target(SpecIx::new(0))),
            },
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
