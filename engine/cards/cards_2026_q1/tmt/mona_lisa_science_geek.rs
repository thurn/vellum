// Generated from the card store by `just card header`: notes go below the end marker.
//! Mona Lisa, Science Geek {2}{G}
//! Legendary Creature — Lizard Mutant, 1/3
//!
//! Reach
//! {T}: Add X mana of any one color, where X is Mona Lisa's power.
// End of the generated card header.
// Provisional (unread d58f84ee1e18, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MonaLisaScienceGeek
    .keywords(Keywords::REACH)
    .abilities(&[Ability::mana_of(
        Cost::TAP,
        &[Term::counted_of_one_color(Amount::Power(Objects::This))],
    )
    .where_x()])
    .card();
