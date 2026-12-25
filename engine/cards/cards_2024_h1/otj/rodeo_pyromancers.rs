// Generated from the card store by `just card header`: notes go below the end marker.
//! Rodeo Pyromancers {3}{R}
//! Creature — Human Mercenary, 3/4
//!
//! Whenever you cast your first spell each turn, add {R}{R}.
// End of the generated card header.
// Provisional (unread dbaace5eccbd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RodeoPyromancers
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(1)),
    )
    .effect(&add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(2)))])
    .card();
