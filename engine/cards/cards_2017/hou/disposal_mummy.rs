// Generated from the card store by `just card header`: notes go below the end marker.
//! Disposal Mummy {2}{W}
//! Creature — Zombie Jackal, 2/3
//!
//! When this creature enters, exile target card from an opponent's graveyard.
// End of the generated card header.
// Provisional (unread 32cb8ca0ea57, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DisposalMummy
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Owned(&Players::EachOpponent),
        ))
        .effect(&exile(target()))])
    .card();
