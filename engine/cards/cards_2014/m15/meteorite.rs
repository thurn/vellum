// Generated from the card store by `just card header`: notes go below the end marker.
//! Meteorite {5}
//! Artifact
//!
//! When this artifact enters, it deals 2 damage to any target.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 13aded22e3b2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Meteorite
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();
