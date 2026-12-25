// Generated from the card store by `just card header`: notes go below the end marker.
//! Retributive Wand {3}
//! Artifact
//!
//! {3}, {T}: This artifact deals 1 damage to any target.
//! When this artifact is put into a graveyard from the battlefield, it deals 5 damage to any
//! target.
// End of the generated card header.
// Provisional (unread fb63fa5d65e9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RetributiveWand
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(5)),
    ])
    .card();
