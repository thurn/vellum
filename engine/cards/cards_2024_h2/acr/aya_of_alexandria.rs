// Generated from the card store by `just card header`: notes go below the end marker.
//! Aya of Alexandria {2}{R}{W}
//! Legendary Creature — Human Assassin, 4/3
//!
//! Menace, lifelink
//! Whenever a historic creature you control deals combat damage to a player, create a 1/1 black
//! Assassin creature token with menace. (Artifacts, legendaries, and Sagas are historic.)
// End of the generated card header.
// Provisional (unread 17c3f1cc1dc9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Aya of Alexandria
use vellum_card::{Dealing, DealtTo, Subject};
static ASSASSIN: CardDef = Token::AssassinToken.keywords(Keywords::MENACE).card();

pub static CARD: CardDef = Printed::AyaOfAlexandria
    .keywords(Keywords::LIFELINK.union(Keywords::MENACE))
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Historic,
        ])),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&create_tokens(you(), &ASSASSIN, 1))])
    .card()
    .creating(&[&ASSASSIN]);
