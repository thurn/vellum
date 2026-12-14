// Generated from the card store by `just card header`: notes go below the end marker.
//! Blackblade Reforged {2}
//! Legendary Artifact — Equipment
//!
//! Equipped creature gets +1/+1 for each land you control.
//! Equip legendary creature {3}
//! Equip {7}
// End of the generated card header.

use crate::prelude::*;

/// "Equip legendary creature": a legendary creature you control.
static LEGENDARY_CREATURE: [TargetSpec; 1] = [TargetSpec::permanent(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Supertypes(Supertypes::LEGENDARY),
]))];

/// "For each land you control".
const LANDS_YOU_CONTROL: Amount = Amount::Count(&permanents(Filter::All(&[land(), yours()])));

pub static CARD: CardDef = Printed::BlackbladeReforged
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::plus_pt_by(
                &LANDS_YOU_CONTROL,
                &LANDS_YOU_CONTROL,
            )],
        }),
        Ability::equip_quality(&LEGENDARY_CREATURE, mana("{3}")),
        Ability::equip(mana("{7}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
