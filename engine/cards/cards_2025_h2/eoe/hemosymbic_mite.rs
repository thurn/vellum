// Generated from the card store by `just card header`: notes go below the end marker.
//! Hemosymbic Mite {G}
//! Creature — Mite, 1/1
//!
//! Whenever this creature becomes tapped, another target creature you control gets +X/+X until end
//! of turn, where X is this creature's power.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HemosymbicMite
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(
                &Amount::Power(Objects::This),
                &Amount::Power(Objects::This),
            )],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
