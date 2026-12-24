// Generated from the card store by `just card header`: notes go below the end marker.
//! Saurian Symbiote {3}{G}
//! Creature — Fungus Dinosaur, 2/3
//!
//! Reach (This creature can block creatures with flying.)
//! When this creature enters, choose one —
//! • Put a +1/+1 counter on this creature.
//! • Create a 1/1 green Saproling creature token.
// End of the generated card header.
// Provisional (unread 9be1e65222b3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Saurian Symbiote
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::SaurianSymbiote
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(&add_counters(this(), CounterKind::PlusOne, 1), &[]),
            Mode::new(&create_tokens(you(), &SAPROLING, 1), &[]),
        ])),
    ])
    .card()
    .creating(&[&SAPROLING]);
