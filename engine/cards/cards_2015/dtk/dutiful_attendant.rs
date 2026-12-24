// Generated from the card store by `just card header`: notes go below the end marker.
//! Dutiful Attendant {2}{B}
//! Creature — Human Warrior, 1/2
//!
//! When this creature dies, return another target creature card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread a74486c7e4ed, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DutifulAttendant
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(
            &TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&return_to_hand(target()))])
    .card();
