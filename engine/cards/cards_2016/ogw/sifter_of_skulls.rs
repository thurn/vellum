// Generated from the card store by `just card header`: notes go below the end marker.
//! Sifter of Skulls {3}{B}
//! Creature — Eldrazi, 4/3
//!
//! Devoid (This card has no color.)
//! Whenever another nontoken creature you control dies, create a 1/1 colorless Eldrazi Scion
//! creature token. It has "Sacrifice this token: Add {C}." ({C} represents colorless mana.)
// End of the generated card header.
// Provisional (unread 2f611779dd1c, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SCION;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SifterOfSkulls
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &ELDRAZI_SCION, 1))])
    .card()
    .creating(&[&ELDRAZI_SCION]);
