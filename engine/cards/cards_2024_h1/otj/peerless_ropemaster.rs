// Generated from the card store by `just card header`: notes go below the end marker.
//! Peerless Ropemaster {4}{U}
//! Creature — Human Rogue, 4/4
//!
//! When this creature enters, return up to one target tapped creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 467b57bfdc02, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PeerlessRopemaster
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
