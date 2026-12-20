// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Nation Archers {3}{R}
//! Creature — Human Archer, 3/4
//!
//! Reach (This creature can block creatures with flying.)
//! {5}: This creature deals 2 damage to each opponent. Create a 2/2 red Soldier creature token.
// End of the generated card header.
// Phase draft 38ed6b4bc1d7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Fire Nation Archers
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::FireNationArchers
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{5}"))).effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(2),
            },
            create_tokens(you(), &SOLDIER, 1),
        ])),
    ])
    .card()
    .creating(&[&SOLDIER]);
