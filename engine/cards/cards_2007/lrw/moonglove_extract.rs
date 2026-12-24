// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonglove Extract {3}
//! Artifact
//!
//! Sacrifice this artifact: It deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread e122593533dc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoongloveExtract
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])
    .card();
