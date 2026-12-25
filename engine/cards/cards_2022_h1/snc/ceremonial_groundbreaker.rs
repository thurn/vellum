// Generated from the card store by `just card header`: notes go below the end marker.
//! Ceremonial Groundbreaker {1}{G}{W}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+1 and has trample.
//! Equip Citizen {1}
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CITIZEN_YOU_CONTROL: [TargetSpec; 1] = [TargetSpec::permanent(Filter::All(&[
    creature(),
    yours(),
    Filter::Subtype(Subtype::Citizen),
]))];

pub static CARD: CardDef = Printed::CeremonialGroundbreaker
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 1),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::equip_quality(&CITIZEN_YOU_CONTROL, mana("{1}")),
        Ability::equip(mana("{3}")),
    ])
    .card();
