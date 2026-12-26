// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian War Beast {3}
//! Artifact Creature — Phyrexian Beast, 3/4
//!
//! When this creature leaves the battlefield, sacrifice a land and this creature deals 1 damage to
//! you.
// End of the generated card header.
// Provisional (unread d54b32eea79a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianWarBeast
    .abilities(&[Ability::triggered(&Trigger::LEAVES).effect(&sequence(&[
        sacrifice_chosen(you(), Filter::Types(Types::LAND), 1),
        deal_damage_to(you(), 1),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(1, Reference::Name)])])
    .card();
