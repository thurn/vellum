// Generated from the card store by `just card header`: notes go below the end marker.
//! Anointer Priest {1}{W}
//! Creature — Human Cleric, 1/3
//!
//! Whenever a creature token you control enters, you gain 1 life.
//! Embalm {3}{W} ({3}{W}, Exile this card from your graveyard: Create a token that's a copy of it,
//! except it's a white Zombie Human Cleric with no mana cost. Embalm only as a sorcery.)
// End of the generated card header.
// Phase draft 621d242207ae: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Token,
    ])),
);

pub static CARD: CardDef = Printed::AnointerPriest
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 1)),
        Ability::embalm(mana("{3}{W}"), 0),
    ])
    .excepts(&[EMBALMED])
    .card();
