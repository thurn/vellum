// Generated from the card store by `just card header`: notes go below the end marker.
//! Web-Shooters {1}{W}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 and has reach and "Whenever this creature attacks, tap target
//! creature an opponent controls."
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WebShooters
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::grant(0),
                Modification::AddKeywords(Keywords::REACH),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&Effect::Tap(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
