// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghitu War Cry {2}{R}
//! Enchantment
//!
//! {R}: Target creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft 1cf812208bae: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhituWarCry
    .abilities(&[Ability::activated(Cost::mana(mana("{R}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
