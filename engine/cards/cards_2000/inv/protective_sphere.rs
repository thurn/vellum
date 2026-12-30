// Generated from the card store by `just card header`: notes go below the end marker.
//! Protective Sphere {2}{W}
//! Enchantment
//!
//! {1}, Pay 1 life: Prevent all damage that would be dealt to you this turn by a source of your
//! choice that shares a color with the mana spent on this activation cost. (Colorless mana prevents
//! no damage.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProtectiveSphere
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::Life(1)])).effect(&prevent_damage(
            Recipients::Players(you()),
            Prevention::All,
            Some(&Filter::SharesColorWithActivationMana),
            PreventSide::To,
            false,
        )),
    ])
    .card();
