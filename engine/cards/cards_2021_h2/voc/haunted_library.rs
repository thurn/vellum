// Generated from the card store by `just card header`: notes go below the end marker.
//! Haunted Library {1}{W}
//! Enchantment
//!
//! Whenever a creature an opponent controls dies, you may pay {1}. If you do, create a 1/1 white
//! Spirit creature token with flying.
// End of the generated card header.
// Phase draft ffe2edf0bbee: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Haunted Library
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ])),
);
static SPIRIT: CardDef = Token::SpiritTokenW11.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::HauntedLibrary
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        may_pay(you(), mana("{1}")),
        if_then(if_you_do(), &create_tokens(you(), &SPIRIT, 1)),
    ]))])
    .card()
    .creating(&[&SPIRIT]);
