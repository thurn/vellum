// Generated from the card store by `just card header`: notes go below the end marker.
//! Hyrax Tower Scout {2}{G}
//! Creature — Human Scout, 3/3
//!
//! When this creature enters, untap target creature.
// End of the generated card header.
// Provisional (unread 68d9b366fc51, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HyraxTowerScout
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&Effect::Untap(target()))])
    .card();
