// Generated from the card store by `just card header`: notes go below the end marker.
//! Noxious Ghoul {3}{B}{B}
//! Creature — Zombie, 3/3
//!
//! Whenever this creature or another Zombie enters, all non-Zombie creatures get -1/-1 until end of
//! turn.
// End of the generated card header.
// Provisional (unread ccddf1045dfc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoxiousGhoul
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Enters,
                vellum_card::Subject::ThisOr(Filter::Subtype(Subtype::Zombie)),
            )
        },
    )
    .effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Subtype(Subtype::Zombie)),
        ])),
        &[Modification::ModifyPt(-1, -1)],
        Duration::EndOfTurn,
    ))])
    .card();
