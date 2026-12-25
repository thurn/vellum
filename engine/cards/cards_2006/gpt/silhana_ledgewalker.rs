// Generated from the card store by `just card header`: notes go below the end marker.
//! Silhana Ledgewalker {1}{G}
//! Creature — Elf Rogue, 1/1
//!
//! Hexproof (This creature can't be the target of spells or abilities your opponents control.)
//! This creature can't be blocked except by creatures with flying.
// End of the generated card header.
// Provisional (unread a647c60d7ebd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilhanaLedgewalker
    .keywords(Keywords::HEXPROOF)
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::OnlyMatching(&Filter::Keywords(Keywords::FLYING)),
    ))])
    .card();
