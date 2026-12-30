// Generated from the card store by `just card header`: notes go below the end marker.
//! Olivia's Wrath {4}{B}
//! Sorcery
//!
//! Each non-Vampire creature gets -X/-X until end of turn, where X is the number of Vampires you
//! control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OliviasWrath
    .abilities(&[Ability::spell().where_x().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Subtype(Subtype::Vampire)),
        ])),
        &[Modification::minus_pt_by(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Vampire),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Vampire),
                Filter::Whose(&Players::You),
            ]))),
        )],
        Duration::EndOfTurn,
    ))])
    .wordings(&[Wording::of(0).says_each()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
