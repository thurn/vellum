// Generated from the card store by `just card header`: notes go below the end marker.
//! Tethered Griffin {W}
//! Creature — Griffin, 2/3
//!
//! Flying
//! When you control no enchantments, sacrifice this creature.
// End of the generated card header.
// Provisional (unread b5d1e8ca10c4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TetheredGriffin
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::state(&Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::ENCHANTMENT),
            yours(),
        ]))),
        Comparison::Equal,
        Amount::Fixed(0),
    )))
    .effect(&sacrifice(this()))])
    .card();
