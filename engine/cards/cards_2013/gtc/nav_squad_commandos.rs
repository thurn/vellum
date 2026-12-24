// Generated from the card store by `just card header`: notes go below the end marker.
//! Nav Squad Commandos {4}{W}
//! Creature — Human Soldier, 3/5
//!
//! Battalion — Whenever this creature and at least two other creatures attack, this creature gets
//! +1/+1 until end of turn. Untap it.
// End of the generated card header.
// Provisional (unread ad69d87e62c2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NavSquadCommandos
    .abilities(&[Ability::triggered(&Trigger::BATTALION)
        .battalion()
        .effect(&sequence(&[
            modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
            Effect::Untap(this()),
        ]))])
    .card();
