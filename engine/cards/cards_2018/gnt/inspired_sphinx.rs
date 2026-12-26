// Generated from the card store by `just card header`: notes go below the end marker.
//! Inspired Sphinx {5}{U}{U}
//! Creature — Sphinx, 5/5
//!
//! Flying
//! When this creature enters, draw cards equal to the number of opponents you have.
//! {3}{U}: Create a 1/1 colorless Thopter artifact creature token with flying.
// End of the generated card header.
// Provisional (unread 81649d73b25e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Inspired Sphinx
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::InspiredSphinx
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&Effect::Draw {
            player: you(),
            count: Amount::PlayersWho(Players::EachOpponent, &Condition::All(&[])),
        }),
        Ability::activated(Cost::mana(mana("{3}{U}"))).effect(&create_tokens(you(), &THOPTER, 1)),
    ])
    .card()
    .creating(&[&THOPTER]);
