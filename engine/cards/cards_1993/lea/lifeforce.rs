// Generated from the card store by `just card header`: notes go below the end marker.
//! Lifeforce {G}{G}
//! Enchantment
//!
//! {G}{G}: Counter target black spell.
// End of the generated card header.
// Phase draft 467b33c442ed: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Lifeforce
    .abilities(&[Ability::activated(Cost::mana(mana("{G}{G}")))
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Colors(Colors::BLACK),
        ))
        .effect(&counter(target()))])
    .card();
