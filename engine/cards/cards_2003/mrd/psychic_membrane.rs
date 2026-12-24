// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychic Membrane {2}{U}
//! Creature — Wall, 0/3
//!
//! Defender (This creature can't attack.)
//! Whenever this creature blocks, you may draw a card.
// End of the generated card header.
// Provisional (unread 9e99a4742913, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PsychicMembrane
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::triggered(&Trigger::BLOCKS).effect(&may(you(), &draw(you(), 1)))])
    .card();
