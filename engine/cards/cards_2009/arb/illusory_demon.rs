// Generated from the card store by `just card header`: notes go below the end marker.
//! Illusory Demon {1}{U}{B}
//! Creature — Demon Illusion, 4/3
//!
//! Flying
//! When you cast a spell, sacrifice this creature.
// End of the generated card header.
// Provisional (unread 703cb84e95ba, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IllusoryDemon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).effect(&sacrifice(this())),
    ])
    .card();
