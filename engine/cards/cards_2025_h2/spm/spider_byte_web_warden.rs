// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider-Byte, Web Warden {2}{U}
//! Legendary Creature — Spider Avatar Hero, 2/2
//!
//! When Spider-Byte enters, return up to one target nonland permanent to its owner's hand.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiderByteWebWarden
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&return_to_hand(target()))])
    .card();
