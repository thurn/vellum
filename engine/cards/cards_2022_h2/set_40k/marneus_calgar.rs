// Generated from the card store by `just card header`: notes go below the end marker.
//! Marneus Calgar {2}{W}{U}{B}
//! Legendary Creature — Astartes Warrior, 3/5
//!
//! Double strike
//! Master Tactician — Whenever one or more tokens you control enter, draw a card.
//! Chapter Master — {6}: Create two 2/2 white Astartes Warrior creature tokens with vigilance.
// End of the generated card header.
// Provisional (unread 6b48cd93906f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Marneus Calgar
static ASTARTES_WARRIOR: CardDef = Token::AstartesWarriorTokenW
    .keywords(Keywords::VIGILANCE)
    .card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[Filter::Whose(&Players::You), Filter::Token])),
)
.batched();

pub static CARD: CardDef = Printed::MarneusCalgar
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[
        Ability::triggered(&TRIGGER_1).effect(&draw(you(), 1)),
        Ability::activated(Cost::mana(mana("{6}"))).effect(&create_tokens(
            you(),
            &ASTARTES_WARRIOR,
            2,
        )),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Master Tactician"),
        FlavorWord::new(1, "Chapter Master"),
    ])
    .card()
    .creating(&[&ASTARTES_WARRIOR]);
