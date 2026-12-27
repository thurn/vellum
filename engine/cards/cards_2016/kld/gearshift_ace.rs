// Generated from the card store by `just card header`: notes go below the end marker.
//! Gearshift Ace {1}{W}
//! Creature — Dwarf Pilot, 2/1
//!
//! First strike
//! Whenever this creature crews a Vehicle, that Vehicle gains first strike until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GearshiftAce
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::crews(vellum_card::Subject::This)).effect(&modify(
            Objects::TriggeredOn,
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
