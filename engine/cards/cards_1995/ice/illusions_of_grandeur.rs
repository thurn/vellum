// Generated from the card store by `just card header`: notes go below the end marker.
//! Illusions of Grandeur {3}{U}
//! Enchantment
//!
//! Cumulative upkeep {2} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! When this enchantment enters, you gain 20 life.
//! When this enchantment leaves the battlefield, you lose 20 life.
// End of the generated card header.
// Provisional (unread dfd67e30a377, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IllusionsOfGrandeur
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{2}"))),
        when_enters(&gain_life(you(), 20)),
        Ability::triggered(&Trigger::LEAVES).effect(&lose_life(you(), 20)),
    ])
    .card();
