// Generated from the card store by `just card header`: notes go below the end marker.
//! Surrakar Banisher {4}{U}
//! Creature — Surrakar, 3/3
//!
//! When this creature enters, you may return target tapped creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 9e180a88e93b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurrakarBanisher
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
        ))
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
