// Generated from the card store by `just card header`: notes go below the end marker.
//! Akki Raider {1}{R}
//! Creature — Goblin Warrior, 2/1
//!
//! Whenever a land is put into a graveyard from the battlefield, this creature gets +1/+0 until end
//! of turn.
// End of the generated card header.
// Phase draft 6a269055eed4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AkkiRaider
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::A(Filter::Types(Types::LAND)),
            )
        },
    )
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
