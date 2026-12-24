// Generated from the card store by `just card header`: notes go below the end marker.
//! Exclusion Mage {2}{U}
//! Creature — Human Wizard, 2/2
//!
//! When this creature enters, return target creature an opponent controls to its owner's hand.
// End of the generated card header.
// Provisional (unread f8c5111e5496, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExclusionMage
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
