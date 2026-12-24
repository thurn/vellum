// Generated from the card store by `just card header`: notes go below the end marker.
//! Dispersal Technician {4}{U}
//! Creature — Vedalken Artificer, 3/2
//!
//! When this creature enters, you may return target artifact to its owner's hand.
// End of the generated card header.
// Provisional (unread e3a443e198ba, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DispersalTechnician
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
