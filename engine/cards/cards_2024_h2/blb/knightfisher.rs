// Generated from the card store by `just card header`: notes go below the end marker.
//! Knightfisher {3}{U}{U}
//! Creature — Bird Knight, 4/5
//!
//! Flying
//! Whenever another nontoken Bird you control enters, create a 1/1 blue Fish creature token.
// End of the generated card header.
// Provisional (unread 9394e7d5b4de, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Knightfisher
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Bird),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);
static FISH: CardDef = Token::FishToken.card();

pub static CARD: CardDef = Printed::Knightfisher
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &FISH, 1))])
    .card()
    .creating(&[&FISH]);
