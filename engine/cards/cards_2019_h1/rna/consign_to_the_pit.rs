// Generated from the card store by `just card header`: notes go below the end marker.
//! Consign to the Pit {5}{B}
//! Sorcery
//!
//! Destroy target creature. Consign to the Pit deals 2 damage to that creature's controller.
// End of the generated card header.
// Provisional (unread cf39bd76ec2b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConsignToThePit
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy(target()),
            deal_damage_to(controller_of(target()), 2),
        ]))])
    .card();
