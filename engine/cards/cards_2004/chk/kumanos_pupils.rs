// Generated from the card store by `just card header`: notes go below the end marker.
//! Kumano's Pupils {4}{R}
//! Creature — Human Shaman, 3/3
//!
//! If a creature dealt damage by this creature this turn would die, exile it instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A creature this creature dealt damage to this turn.
const BURNED: Filter = Filter::All(&[creature(), Filter::DealtDamageByThisThisTurn]);

pub static CARD: CardDef = Printed::KumanosPupils
    .abilities(&[Ability::replacing(&Replacement::dies_to(
        &BURNED,
        Zone::Exile,
    ))])
    .card();
