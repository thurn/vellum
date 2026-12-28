// Generated from the card store by `just card header`: notes go below the end marker.
//! DOT-7 Repair Squad {3}{W}
//! Artifact Creature — Robot, 3/3
//!
//! Flying
//! {1}{W}: Untap target creature. Activate only as a sorcery and only once each turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Dot7RepairSquad
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{W}")))
        .once_each_turn()
        .as_a_sorcery()
        .target(&TargetSpec::creature())
        .effect(&Effect::Untap(target()))])
    .card();
