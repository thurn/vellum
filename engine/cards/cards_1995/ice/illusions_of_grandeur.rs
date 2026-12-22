// Generated from the card store by `just card header`: notes go below the end marker.
//! Illusions of Grandeur {3}{U}
//! Enchantment
//!
//! Cumulative upkeep {2} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! When this enchantment enters, you gain 20 life.
//! When this enchantment leaves the battlefield, you lose 20 life.
// End of the generated card header.
// Phase draft dfd67e30a377: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IllusionsOfGrandeur
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{2}"))),
        when_enters(&gain_life(you(), 20)),
        Ability::triggered(&Trigger::LEAVES).effect(&lose_life(you(), 20)),
    ])
    .card();
