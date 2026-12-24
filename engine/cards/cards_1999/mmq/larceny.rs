// Generated from the card store by `just card header`: notes go below the end marker.
//! Larceny {3}{B}{B}
//! Enchantment
//!
//! Whenever a creature you control deals combat damage to a player, that player discards a card.
// End of the generated card header.
// Provisional (unread 3f315039c1e4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::Larceny
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&discard(that_player(), 1))])
    .card();
