// Generated from the card store by `just card header`: notes go below the end marker.
//! Barbed-Back Wurm {4}{B}
//! Creature — Wurm, 4/3
//!
//! {B}: Target green creature blocking this creature gets -1/-1 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarbedBackWurm
    .abilities(&[Ability::activated(Cost::mana(mana("{B}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::GREEN),
                Filter::InCombatWith(CombatSide::Blocking, &this()),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
