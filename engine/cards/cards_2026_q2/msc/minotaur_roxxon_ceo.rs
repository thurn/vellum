// Generated from the card store by `just card header`: notes go below the end marker.
//! Minotaur, Roxxon CEO {4}{B}{B}
//! Legendary Creature — Minotaur Villain, 4/4
//!
//! Whenever Minotaur, Roxxon CEO or another nontoken creature dies, you create a 2/1 black Villain
//! creature token with menace. (It can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (unread f7f378ba6898, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Minotaur, Roxxon CEO
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
    ])),
);
static VILLAIN: CardDef = Token::VillainToken.keywords(Keywords::MENACE).card();

pub static CARD: CardDef = Printed::MinotaurRoxxonCeo
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &VILLAIN, 1))])
    .wordings(&[Wording::of(0).says_you()])
    .card()
    .creating(&[&VILLAIN]);
