// Generated from the card store by `just card header`: notes go below the end marker.
//! Rimekin Recluse {2}{U}
//! Creature — Elemental Wizard, 3/2
//!
//! When this creature enters, return up to one other target creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 9692dff91401, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RimekinRecluse
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other(),
        )
        .effect(&return_to_hand(target()))])
    .card();
