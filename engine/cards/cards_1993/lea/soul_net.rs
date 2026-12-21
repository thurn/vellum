// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Net {1}
//! Artifact
//!
//! Whenever a creature dies, you may pay {1}. If you do, you gain 1 life.
// End of the generated card header.
// Phase draft f785b1c18c02: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulNet
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&sequence(&[
        may_pay(you(), mana("{1}")),
        if_then(if_you_do(), &gain_life(you(), 1)),
    ]))])
    .card();
