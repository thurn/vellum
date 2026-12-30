// Generated from the card store by `just card header`: notes go below the end marker.
//! Safeguard {3}{W}{W}
//! Enchantment
//!
//! {2}{W}: Prevent all combat damage that would be dealt by target creature this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Safeguard
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{W}")))
        .target(&TargetSpec::creature())
        .effect(&prevent_all_combat_damage(target(), PreventSide::By))])
    .card();
