// Generated from the card store by `just card header`: notes go below the end marker.
//! Olivia's Attendants {4}{R}{R}
//! Creature — Vampire, 6/6
//!
//! Menace
//! Whenever this creature deals damage, create that many Blood tokens. (They're artifacts with
//! "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
//! {2}{R}: This creature deals 1 damage to any target.
// End of the generated card header.
// Phase draft 8f5c8797087c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::BLOOD;

pub static CARD: CardDef = Printed::OliviasAttendants
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE).effect(&create_tokens_arriving(
            you(),
            &BLOOD,
            Amount::Carried,
            Arrival::NONE,
        )),
        Ability::activated(Cost::mana(mana("{2}{R}")))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
    ])
    .card()
    .creating(&[&BLOOD]);
