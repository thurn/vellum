// Generated from the card store by `just card header`: notes go below the end marker.
//! Baloth Null {4}{B}{G}
//! Creature — Zombie Beast, 4/5
//!
//! When this creature enters, return up to two target creature cards from your graveyard to your
//! hand.
// End of the generated card header.
// Provisional (unread fbf049eb554f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalothNull
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to(
            2,
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
