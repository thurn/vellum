// Generated from the card store by `just card header`: notes go below the end marker.
//! Drogskol Cavalry {5}{W}{W}
//! Creature — Spirit Knight, 4/4
//!
//! Flying
//! Whenever another Spirit you control enters, you gain 2 life.
//! {3}{W}: Create a 1/1 white Spirit creature token with flying.
// End of the generated card header.
// Provisional (unread 3fe98f381d24, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Drogskol Cavalry
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Spirit),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::DrogskolCavalry
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&TRIGGER_1).effect(&gain_life(you(), 2)),
        Ability::activated(Cost::mana(mana("{3}{W}"))).effect(&create_tokens(you(), &SPIRIT, 1)),
    ])
    .card()
    .creating(&[&SPIRIT]);
