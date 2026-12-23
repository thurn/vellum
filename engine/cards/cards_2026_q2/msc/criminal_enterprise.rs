// Generated from the card store by `just card header`: notes go below the end marker.
//! Criminal Enterprise {2}{B}
//! Enchantment
//!
//! When this enchantment enters, create a 2/1 black Villain creature token with menace. (It can't
//! be blocked except by two or more creatures.)
//! Whenever a Villain you control dies, this enchantment deals 1 damage to each opponent and you
//! gain 1 life.
// End of the generated card header.
// Phase draft 0f4e599f071e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Criminal Enterprise
static VILLAIN: CardDef = Token::VillainToken.keywords(Keywords::MENACE).card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Villain),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::CriminalEnterprise
    .abilities(&[
        when_enters(&create_tokens(you(), &VILLAIN, 1)),
        Ability::triggered(&TRIGGER_1).effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(1),
            },
            gain_life(you(), 1),
        ])),
    ])
    .card()
    .creating(&[&VILLAIN]);
