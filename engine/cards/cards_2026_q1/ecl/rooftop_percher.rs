// Generated from the card store by `just card header`: notes go below the end marker.
//! Rooftop Percher {5}
//! Creature — Shapeshifter, 3/3
//!
//! Changeling (This card is every creature type.)
//! Flying
//! When this creature enters, exile up to two target cards from graveyards. You gain 3 life.
// End of the generated card header.
// Provisional (unread 6ae7c9987c43, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RooftopPercher
    .keywords(Keywords::CHANGELING.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to(
            2,
            TargetKind::GraveyardCard,
            Filter::Any,
        ))
        .effect(&sequence(&[exile(target()), gain_life(you(), 3)]))])
    .card();
