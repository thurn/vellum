// Generated from the card store by `just card header`: notes go below the end marker.
//! Worship {3}{W}
//! Enchantment
//!
//! If you control a creature, damage that would reduce your life total to less than 1 reduces it to
//! 1 instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Worship
    .abilities(&[
        Ability::replacing(&Replacement::damage_life_floor(1)).only_if(&Condition::Compare(
            Amount::Count(&permanents(creature_you_control())),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
    ])
    .card();
