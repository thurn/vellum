// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashen Firebeast {6}{R}{R}
//! Creature — Elemental Beast, 6/6
//!
//! {1}{R}: This creature deals 1 damage to each creature without flying.
// End of the generated card header.
// Provisional (unread 475d2f758b9e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshenFirebeast
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]))),
            amount: Amount::Fixed(1),
        }),
    ])
    .card();
