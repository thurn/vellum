// Generated from the card store by `just card header`: notes go below the end marker.
//! Righteous Aura {1}{W}
//! Enchantment
//!
//! {W}, Pay 2 life: The next time a source of your choice would deal damage to you this turn,
//! prevent that damage.
// End of the generated card header.
// Provisional (unread 95440beeb86a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RighteousAura
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::Life(2)])).effect(&prevent_damage(
            Recipients::Players(you()),
            Prevention::NextTime,
            Some(&Filter::Any),
            PreventSide::To,
            false,
        )),
    ])
    .card();
