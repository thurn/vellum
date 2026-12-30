// Generated from the card store by `just card header`: notes go below the end marker.
//! Samite Sanctuary {2}{W}
//! Enchantment
//!
//! {2}: Prevent the next 1 damage that would be dealt to target creature this turn. Any player may
//! activate this ability.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SamiteSanctuary
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .any_player()
        .target(&TargetSpec::creature())
        .effect(&prevent_next_damage(Recipients::Permanents(target()), 1))])
    .card();
