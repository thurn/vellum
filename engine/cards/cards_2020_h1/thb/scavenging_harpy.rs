// Generated from the card store by `just card header`: notes go below the end marker.
//! Scavenging Harpy {2}{B}
//! Creature — Harpy, 2/1
//!
//! Flying
//! When this creature enters, exile target card from an opponent's graveyard.
// End of the generated card header.
// Provisional (unread 8633e8222faa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScavengingHarpy
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Owned(&Players::EachOpponent),
        ))
        .effect(&exile(target()))])
    .card();
