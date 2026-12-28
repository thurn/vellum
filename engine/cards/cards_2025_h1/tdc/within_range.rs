// Generated from the card store by `just card header`: notes go below the end marker.
//! Within Range {3}{B}
//! Enchantment
//!
//! When this enchantment enters, create two 1/1 red Warrior creature tokens.
//! Whenever you attack, each opponent loses life equal to the number of creatures attacking them.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WARRIOR: CardDef = Token::WarriorToken.card();

pub static CARD: CardDef = Printed::WithinRange
    .abilities(&[
        when_enters(&create_tokens(you(), &WARRIOR, 2)),
        Ability::triggered(&Trigger::attack(Players::You)).effect(&for_each_player(
            each_opponent(),
            &Effect::LoseLife {
                player: that_player(),
                amount: Amount::Count(&permanents(Filter::All(&[
                    creature(),
                    Filter::AttackingPlayer(&Players::ThatPlayer),
                ]))),
            },
        )),
    ])
    .card()
    .creating(&[&WARRIOR]);
