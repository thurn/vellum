// Generated from the card store by `just card header`: notes go below the end marker.
//! Rooftop Bypass {1}{U}{B}
//! Enchantment
//!
//! Whenever one or more nontoken creatures you control deal combat damage to a player, create a 1/1
//! black Assassin creature token with menace. (It can't be blocked except by two or more
//! creatures.)
// End of the generated card header.
// Provisional (unread 8074777b91e7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rooftop Bypass
const TRIGGER_0: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ]),
    Players::EachPlayer,
);
static ASSASSIN: CardDef = Token::AssassinToken.keywords(Keywords::MENACE).card();

pub static CARD: CardDef = Printed::RooftopBypass
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &ASSASSIN, 1))])
    .card()
    .creating(&[&ASSASSIN]);
