// Generated from the card store by `just card header`: notes go below the end marker.
//! Malevolent Chandelier {6}
//! Artifact Creature — Construct, 4/4
//!
//! Flying
//! {2}: Put target card from a graveyard on the bottom of its owner's library. Activate only as a
//! sorcery.
// End of the generated card header.
// Phase draft 713bee17bb5c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MalevolentChandelier
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .as_a_sorcery()
        .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
        .effect(&put_into_library(target(), LibraryPosition::Bottom))])
    .card();
