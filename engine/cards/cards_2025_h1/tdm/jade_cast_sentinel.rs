// Generated from the card store by `just card header`: notes go below the end marker.
//! Jade-Cast Sentinel {4}
//! Artifact Creature — Ape Snake, 1/5
//!
//! Reach
//! {2}, {T}: Put target card from a graveyard on the bottom of its owner's library.
// End of the generated card header.
// Provisional (unread 0006c4e7a3e1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JadeCastSentinel
    .keywords(Keywords::REACH)
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&put_into_library(target(), LibraryPosition::Bottom))],
    )
    .card();
