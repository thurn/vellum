// Generated from the card store by `just card header`: notes go below the end marker.
//! Devilish Valet {2}{R}
//! Creature — Devil Warrior, 1/3
//!
//! Trample, haste
//! Alliance — Whenever another creature you control enters, double this creature's power until end
//! of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::DevilishValet
    .keywords(Keywords::TRAMPLE.union(Keywords::HASTE))
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        Subject::Another(creature_you_control()),
    ))
    .effect(&modify(
        this(),
        &[Modification::MultiplyPt {
            factor: 2,
            power: true,
            toughness: false,
        }],
        Duration::EndOfTurn,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Alliance")])
    .card();
