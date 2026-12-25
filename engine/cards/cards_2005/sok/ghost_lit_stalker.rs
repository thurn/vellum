// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghost-Lit Stalker {B}
//! Creature — Spirit, 1/1
//!
//! {4}{B}, {T}: Target player discards two cards. Activate only as a sorcery.
//! Channel — {5}{B}{B}, Discard this card: Target player discards four cards. Activate only as a
//! sorcery.
// End of the generated card header.
// Provisional (unread 94dc04ba3b48, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhostLitStalker
    .abilities(&[
        Ability::activated(Cost::of(mana("{4}{B}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 2)),
        Ability::channel(mana("{5}{B}{B}"))
            .as_a_sorcery()
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 4)),
    ])
    .card();
