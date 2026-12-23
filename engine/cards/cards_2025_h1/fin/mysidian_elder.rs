// Generated from the card store by `just card header`: notes go below the end marker.
//! Mysidian Elder {2}{R}
//! Creature — Human Wizard, 1/3
//!
//! When this creature enters, create a 0/1 black Wizard creature token with "Whenever you cast a
//! noncreature spell, this token deals 1 damage to each opponent."
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Mysidian Elder
static WIZARD: CardDef = Token::WizardToken
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(1),
            },
        ),
    ])
    .card();

pub static CARD: CardDef = Printed::MysidianElder
    .abilities(&[when_enters(&create_tokens(you(), &WIZARD, 1))])
    .card()
    .creating(&[&WIZARD]);
