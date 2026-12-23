// Generated from the card store by `just card header`: notes go below the end marker.
//! Queen Brahne {2}{R}
//! Legendary Creature — Human Noble, 2/1
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! Whenever Queen Brahne attacks, create a 0/1 black Wizard creature token with "Whenever you cast
//! a noncreature spell, this token deals 1 damage to each opponent."
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Queen Brahne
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

pub static CARD: CardDef = Printed::QueenBrahne
    .abilities(&[
        Ability::prowess(),
        whenever_attacks(&create_tokens(you(), &WIZARD, 1)),
    ])
    .card()
    .creating(&[&WIZARD]);
