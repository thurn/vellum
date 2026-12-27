// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel of Serenity {4}{W}{W}{W}
//! Creature — Angel, 5/6
//!
//! Flying
//! When this creature enters, you may exile up to three other target creatures from the battlefield
//! and/or creature cards from graveyards.
//! When this creature leaves the battlefield, return the exiled cards to their owners' hands.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelOfSerenity
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::up_to(
                    3,
                    TargetKind::PermanentOrGraveyardCard,
                    Filter::Types(Types::CREATURE),
                )
                .other(),
            )
            .effect(&may(you(), &exile_linked(target()))),
        when_leaves(&return_to_hand(exiled_with_this())),
    ])
    .card();
