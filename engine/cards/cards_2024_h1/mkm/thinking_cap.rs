// Generated from the card store by `just card header`: notes go below the end marker.
//! Thinking Cap {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+2.
//! Equip Detective {1}
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Equip Detective": a Detective you control.
static DETECTIVE_YOU_CONTROL: [TargetSpec; 1] = [TargetSpec::permanent(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Subtype(Subtype::Detective),
]))];

pub static CARD: CardDef = Printed::ThinkingCap
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 2)],
        }),
        Ability::equip_quality(&DETECTIVE_YOU_CONTROL, mana("{1}")),
        Ability::equip(mana("{3}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
