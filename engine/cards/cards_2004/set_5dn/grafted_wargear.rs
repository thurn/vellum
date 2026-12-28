// Generated from the card store by `just card header`: notes go below the end marker.
//! Grafted Wargear {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +3/+2.
//! Whenever this Equipment becomes unattached from a permanent, sacrifice that permanent.
//! Equip {0} ({0}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraftedWargear
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 2)],
        }),
        Ability::triggered(&const { Trigger::becomes_unattached(vellum_card::Subject::This) })
            .effect(&sacrifice(Objects::TriggeredOn)),
        Ability::equip(ManaCost::NONE),
    ])
    .card();
