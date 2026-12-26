// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruin Rat {1}{B}
//! Creature — Rat, 1/1
//!
//! Deathtouch
//! When this creature dies, exile target card from an opponent's graveyard.
// End of the generated card header.
// Provisional (unread 159e0b8806c7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuinRat
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Owned(&Players::EachOpponent),
        ))
        .effect(&exile(target()))])
    .card();
