// Generated from the card store by `just card header`: notes go below the end marker.
//! Captive Flame {2}{R}
//! Enchantment
//!
//! {R}: Target creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft c0297e2ea700: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaptiveFlame
    .abilities(&[Ability::activated(Cost::mana(mana("{R}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
