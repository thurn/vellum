// Generated from the card store by `just card header`: notes go below the end marker.
//! Getaway Car {3}
//! Artifact — Vehicle, 4/3
//!
//! Haste
//! Whenever this Vehicle attacks or blocks, return up to one target creature that crewed it this
//! turn to its owner's hand.
//! Crew 1
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREW_MEMBER: TargetSpec = TargetSpec::up_to_one(
    TargetKind::Permanent,
    Filter::All(&[creature(), Filter::CrewedOrSaddledThisThisTurn]),
);

pub static CARD: CardDef = Printed::GetawayCar
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&const { Trigger::ATTACKS.also(&Trigger::BLOCKS) })
            .target(&CREW_MEMBER)
            .effect(&return_to_hand(target())),
        Ability::crew(1),
    ])
    .card();
