// Generated from the card store by `just card header`: notes go below the end marker.
//! Edric, Spymaster of Trest {1}{G}{U}
//! Legendary Creature — Elf Rogue, 2/2
//!
//! Whenever a creature deals combat damage to one of your opponents, its controller may draw a
//! card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ITS_CONTROLLER: Players = Players::ControllerOf(Objects::TriggeredOn);

pub static CARD: CardDef = Printed::EdricSpymasterOfTrest
    .abilities(&[Ability::triggered(
        &Trigger::deals_damage(
            vellum_card::Subject::A(creature()),
            vellum_card::Dealing::Combat,
            vellum_card::DealtTo::Player,
        )
        .whose(Players::EachOpponent),
    )
    .effect(&may(ITS_CONTROLLER, &draw(ITS_CONTROLLER, 1)))])
    .card();
