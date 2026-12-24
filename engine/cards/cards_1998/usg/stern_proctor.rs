// Generated from the card store by `just card header`: notes go below the end marker.
//! Stern Proctor {U}{U}
//! Creature — Human Wizard, 1/2
//!
//! When this creature enters, return target artifact or enchantment to its owner's hand.
// End of the generated card header.
// Provisional (unread e3470d0bf443, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SternProctor
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
