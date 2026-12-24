// Generated from the card store by `just card header`: notes go below the end marker.
//! Filigree Familiar {3}
//! Artifact Creature — Fox, 2/2
//!
//! When this creature enters, you gain 2 life.
//! When this creature dies, draw a card.
// End of the generated card header.
// Provisional (unread c9f12a5cc8b6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiligreeFamiliar
    .abilities(&[
        when_enters(&gain_life(you(), 2)),
        Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1)),
    ])
    .card();
