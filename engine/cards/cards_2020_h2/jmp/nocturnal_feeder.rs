// Generated from the card store by `just card header`: notes go below the end marker.
//! Nocturnal Feeder {2}{B}
//! Creature — Vampire Rogue, 2/1
//!
//! Flying
//! When this creature dies, each opponent loses 2 life and you gain 2 life.
// End of the generated card header.
// Provisional (unread 96d036bac3cc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NocturnalFeeder
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        lose_life(each_opponent(), 2),
        gain_life(you(), 2),
    ]))])
    .card();
