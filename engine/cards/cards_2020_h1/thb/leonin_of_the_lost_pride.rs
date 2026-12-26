// Generated from the card store by `just card header`: notes go below the end marker.
//! Leonin of the Lost Pride {1}{W}
//! Creature — Cat Warrior, 3/1
//!
//! When this creature dies, exile target card from an opponent's graveyard.
// End of the generated card header.
// Provisional (unread 140d9609bb41, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeoninOfTheLostPride
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Owned(&Players::EachOpponent),
        ))
        .effect(&exile(target()))])
    .card();
