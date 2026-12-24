// Generated from the card store by `just card header`: notes go below the end marker.
//! Junktroller {4}
//! Artifact Creature — Golem, 0/6
//!
//! Defender
//! {T}: Put target card from a graveyard on the bottom of its owner's library.
// End of the generated card header.
// Provisional (unread 996f21d8f874, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Junktroller
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
        .effect(&put_into_library(target(), LibraryPosition::Bottom))])
    .card();
