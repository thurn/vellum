// Generated from the card store by `just card header`: notes go below the end marker.
//! Cephalid Aristocrat {4}{U}
//! Creature — Octopus Noble, 3/3
//!
//! Whenever this creature becomes the target of a spell or ability, mill two cards.
// End of the generated card header.
// Provisional (unread 21f37cb6d4e1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CephalidAristocrat
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY).effect(&mill(you(), 2)),
    ])
    .card();
