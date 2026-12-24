// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhystic Deluge {2}{U}
//! Enchantment
//!
//! {U}: Tap target creature unless its controller pays {1}.
// End of the generated card header.
// Provisional (unread 8626367a7cc8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RhysticDeluge
    .abilities(&[Ability::activated(Cost::mana(mana("{U}")))
        .target(&TargetSpec::creature())
        .effect(&unless_pays(
            &Effect::Tap(target()),
            its_controller(),
            mana("{1}"),
        ))])
    .card();
