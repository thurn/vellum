// Generated from the card store by `just card header`: notes go below the end marker.
//! Slimefoot, the Stowaway {1}{B}{G}
//! Legendary Creature — Fungus, 2/3
//!
//! Whenever a Saproling you control dies, Slimefoot deals 1 damage to each opponent and you gain 1
//! life.
//! {4}: Create a 1/1 green Saproling creature token.
// End of the generated card header.
// Phase draft 1a6993c22b1a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Slimefoot, the Stowaway
static SAPROLING: CardDef = Token::SaprolingToken.card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Saproling),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SlimefootTheStowaway
    .abilities(&[
        Ability::triggered(&TRIGGER_1).effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(1),
            },
            gain_life(you(), 1),
        ])),
        Ability::activated(Cost::mana(mana("{4}"))).effect(&create_tokens(you(), &SAPROLING, 1)),
    ])
    .card()
    .creating(&[&SAPROLING]);
