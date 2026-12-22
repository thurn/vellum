// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathgrip {B}{B}
//! Enchantment
//!
//! {B}{B}: Counter target green spell.
// End of the generated card header.
// Phase draft 48a90e309447: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Deathgrip
    .abilities(&[Ability::activated(Cost::mana(mana("{B}{B}")))
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Colors(Colors::GREEN),
        ))
        .effect(&counter(target()))])
    .card();
