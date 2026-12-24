// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghitu War Cry {2}{R}
//! Enchantment
//!
//! {R}: Target creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 1cf812208bae, rulings, ui): `just set debt` says what is left to settle.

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
