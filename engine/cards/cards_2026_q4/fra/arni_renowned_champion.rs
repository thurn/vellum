// Generated from the card store by `just card header`: notes go below the end marker.
//! Arni, Renowned Champion {3}{R}
//! Legendary Creature — Human Berserker, 1/5
//!
//! Trample
//! Whenever another creature you control enters, Arni gets +X/+0 until end of turn, where X is that
//! creature's power.
// End of the generated card header.
// Provisional (unread 1374f6a9375f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ArniRenownedChampion
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&TRIGGER_0).where_x().effect(&modify(
        this(),
        &[Modification::plus_pt_by(
            &Amount::Power(Objects::TriggeredOn),
            &Amount::Fixed(0),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
