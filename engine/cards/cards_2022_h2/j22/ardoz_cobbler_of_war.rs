// Generated from the card store by `just card header`: notes go below the end marker.
//! Ardoz, Cobbler of War {1}{R}
//! Legendary Creature — Goblin Shaman, 1/1
//!
//! Haste
//! Whenever Ardoz or another creature you control enters, that creature gets +2/+0 until end of
//! turn.
//! {3}{R}: Create a 1/1 red Goblin creature token with haste. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 15d0b36dfc63, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ardoz, Cobbler of War
static GOBLIN: CardDef = Token::GoblinToken.keywords(Keywords::HASTE).card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ArdozCobblerOfWar
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&TRIGGER_1).effect(&modify(
            that_card(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{3}{R}")))
            .as_a_sorcery()
            .effect(&create_tokens(you(), &GOBLIN, 1)),
    ])
    .card()
    .creating(&[&GOBLIN]);
