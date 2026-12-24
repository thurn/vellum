// Generated from the card store by `just card header`: notes go below the end marker.
//! Captive Flame {2}{R}
//! Enchantment
//!
//! {R}: Target creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread c0297e2ea700, rulings, ui): `just set debt` says what is left to settle.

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
