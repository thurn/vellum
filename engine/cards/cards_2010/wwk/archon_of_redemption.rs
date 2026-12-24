// Generated from the card store by `just card header`: notes go below the end marker.
//! Archon of Redemption {3}{W}{W}
//! Creature — Archon, 3/4
//!
//! Flying
//! Whenever this creature or another creature you control with flying enters, you may gain life
//! equal to that creature's power.
// End of the generated card header.
// Provisional (unread a5c3449e7aeb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Keywords(Keywords::FLYING),
    ])),
);

pub static CARD: CardDef = Printed::ArchonOfRedemption
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(
        you(),
        &Effect::GainLife {
            player: you(),
            amount: Amount::Power(Objects::TriggeredOn),
        },
    ))])
    .card();
