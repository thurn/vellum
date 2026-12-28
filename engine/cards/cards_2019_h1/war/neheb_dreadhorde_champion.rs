// Generated from the card store by `just card header`: notes go below the end marker.
//! Neheb, Dreadhorde Champion {2}{R}{R}
//! Legendary Creature — Zombie Minotaur Warrior, 5/4
//!
//! Trample
//! Whenever Neheb deals combat damage to a player or planeswalker, you may discard any number of
//! cards. If you do, draw that many cards and add that much {R}. Until end of turn, you don't lose
//! this mana as steps and phases end.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NehebDreadhordeChampion
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER_OR_PLANESWALKER).effect(
            &sequence(&[
                discard_up_to(you(), u8::MAX),
                if_then(
                    if_you_do(),
                    &sequence(&[
                        Effect::Draw {
                            player: you(),
                            count: Amount::ThatMany,
                        },
                        Effect::Mana(ManaGain::Kept {
                            player: Players::You,
                            color: ManaColor::Red,
                            amount: Amount::ThatMany,
                            until: Duration::EndOfTurn,
                        }),
                    ]),
                ),
            ]),
        ),
    ])
    .card();
