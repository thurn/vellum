// Generated from the card store by `just card header`: notes go below the end marker.
//! Orchard Warden {4}{G}{G}
//! Creature — Treefolk Shaman, 4/6
//!
//! Whenever another Treefolk creature you control enters, you may gain life equal to that
//! creature's toughness.
// End of the generated card header.
// Provisional (unread 28b93894c3b5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Subtype(Subtype::Treefolk),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::OrchardWarden
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(
        you(),
        &Effect::GainLife {
            player: you(),
            amount: Amount::Toughness(Objects::TriggeredOn),
        },
    ))])
    .card();
