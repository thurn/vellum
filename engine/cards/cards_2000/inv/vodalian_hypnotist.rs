// Generated from the card store by `just card header`: notes go below the end marker.
//! Vodalian Hypnotist {1}{U}
//! Creature — Merfolk Wizard, 1/1
//!
//! {2}{B}, {T}: Target player discards a card. Activate only as a sorcery.
// End of the generated card header.
// Phase draft 4ed34d25c2ab: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VodalianHypnotist
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 1)),
    ])
    .card();
