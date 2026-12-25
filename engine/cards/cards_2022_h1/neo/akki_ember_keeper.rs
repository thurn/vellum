// Generated from the card store by `just card header`: notes go below the end marker.
//! Akki Ember-Keeper {1}{R}
//! Enchantment Creature — Goblin Warrior, 2/1
//!
//! Whenever a nontoken modified creature you control dies, create a 1/1 colorless Spirit creature
//! token. (Equipment, Auras you control, and counters are modifications.)
// End of the generated card header.
// Provisional (unread d0d0cebc5706, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Akki Ember-Keeper
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
        Filter::Modified,
    ])),
);
static SPIRIT: CardDef = Token::SpiritTokenC11.card();

pub static CARD: CardDef = Printed::AkkiEmberKeeper
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &SPIRIT, 1))])
    .card()
    .creating(&[&SPIRIT]);
