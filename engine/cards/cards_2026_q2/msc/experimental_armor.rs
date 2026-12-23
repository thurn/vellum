// Generated from the card store by `just card header`: notes go below the end marker.
//! Experimental Armor {2}{R}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 and has flying and haste. (It can't be blocked except by creatures
//! with flying or reach. It can attack and {T} as soon as it comes under your control.)
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft 3d49f9bd3422: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExperimentalArmor
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FLYING.union(Keywords::HASTE)),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
