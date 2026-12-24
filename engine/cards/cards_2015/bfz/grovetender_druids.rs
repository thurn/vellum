// Generated from the card store by `just card header`: notes go below the end marker.
//! Grovetender Druids {2}{G}{W}
//! Creature — Elf Druid Ally, 3/3
//!
//! Rally — Whenever this creature or another Ally you control enters, you may pay {1}. If you do,
//! create a 1/1 green Plant creature token.
// End of the generated card header.
// Phase draft f6f873bfc819: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Grovetender Druids
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        Filter::Whose(&Players::You),
    ])),
);
static PLANT: CardDef = Token::PlantToken.card();

pub static CARD: CardDef = Printed::GrovetenderDruids
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        may_pay(you(), mana("{1}")),
        if_then(if_you_do(), &create_tokens(you(), &PLANT, 1)),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Rally")])
    .card()
    .creating(&[&PLANT]);
