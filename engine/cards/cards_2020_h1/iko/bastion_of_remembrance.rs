// Generated from the card store by `just card header`: notes go below the end marker.
//! Bastion of Remembrance {2}{B}
//! Enchantment
//!
//! When this enchantment enters, create a 1/1 white Human Soldier creature token.
//! Whenever a creature you control dies, each opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Phase draft b48608a790be: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Bastion of Remembrance
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::BastionOfRemembrance
    .abilities(&[
        when_enters(&create_tokens(you(), &HUMAN_SOLDIER, 1)),
        Ability::triggered(&TRIGGER_1).effect(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ])),
    ])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
