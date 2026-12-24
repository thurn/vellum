// Generated from the card store by `just card header`: notes go below the end marker.
//! Brotherhood Patriarch {3}{B}
//! Creature — Human Assassin, 4/1
//!
//! When this creature dies, each opponent loses 2 life and you gain 2 life.
// End of the generated card header.
// Provisional (unread c7a61353d3bd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrotherhoodPatriarch
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        lose_life(each_opponent(), 2),
        gain_life(you(), 2),
    ]))])
    .card();
