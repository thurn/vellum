// Generated from the card store by `just card header`: notes go below the end marker.
//! Vodalian Hypnotist {1}{U}
//! Creature — Merfolk Wizard, 1/1
//!
//! {2}{B}, {T}: Target player discards a card. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 4ed34d25c2ab, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VodalianHypnotist
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 1)),
    ])
    .card();
