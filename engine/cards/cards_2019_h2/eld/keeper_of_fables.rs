// Generated from the card store by `just card header`: notes go below the end marker.
//! Keeper of Fables {3}{G}{G}
//! Creature — Cat, 4/5
//!
//! Whenever one or more non-Human creatures you control deal combat damage to a player, draw a
//! card.
// End of the generated card header.
// Provisional (unread 122604635a72, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Subtype(Subtype::Human)),
        Filter::Whose(&Players::You),
    ]),
    Players::EachPlayer,
);

pub static CARD: CardDef = Printed::KeeperOfFables
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1))])
    .card();
