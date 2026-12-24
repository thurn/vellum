// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Fogbringer {3}{U}
//! Creature — Bird Wizard, 2/1
//!
//! Flying
//! When this creature enters, return target land to its owner's hand.
// End of the generated card header.
// Provisional (unread ed1d96dc3671, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenFogbringer
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&return_to_hand(target()))])
    .card();
