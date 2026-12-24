// Generated from the card store by `just card header`: notes go below the end marker.
//! Douse {2}{U}
//! Enchantment
//!
//! {1}{U}: Counter target red spell.
// End of the generated card header.
// Provisional (unread 111751115221, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Douse
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{U}")))
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Colors(Colors::RED),
        ))
        .effect(&counter(target()))])
    .card();
