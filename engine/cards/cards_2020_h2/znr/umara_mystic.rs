// Generated from the card store by `just card header`: notes go below the end marker.
//! Umara Mystic {1}{U}{R}
//! Creature — Merfolk Wizard, 1/3
//!
//! Flying
//! Whenever you cast an instant, sorcery, or Wizard spell, this creature gets +2/+0 until end of
//! turn.
// End of the generated card header.
// Provisional (unread fe24e5b59e0c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const {
        Filter::AnyOf(&[
            Filter::Types(Types::INSTANT),
            Filter::Types(Types::SORCERY),
            Filter::Subtype(Subtype::Wizard),
        ])
    },
);

pub static CARD: CardDef = Printed::UmaraMystic
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
