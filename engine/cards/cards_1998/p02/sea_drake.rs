// Generated from the card store by `just card header`: notes go below the end marker.
//! Sea Drake {2}{U}
//! Creature — Drake, 4/3
//!
//! Flying
//! When this creature enters, return two target lands you control to their owner's hand.
// End of the generated card header.
// Provisional (unread cfa37d31e81e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeaDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::exactly(
            2,
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
