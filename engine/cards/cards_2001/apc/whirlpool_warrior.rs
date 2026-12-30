// Generated from the card store by `just card header`: notes go below the end marker.
//! Whirlpool Warrior {2}{U}
//! Creature — Merfolk Warrior, 2/2
//!
//! When this creature enters, shuffle the cards from your hand into your library, then draw that
//! many cards.
//! {R}, Sacrifice this creature: Each player shuffles the cards from their hand into their library,
//! then draws that many cards.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhirlpoolWarrior
    .abilities(&[
        when_enters(&sequence(&[
            shuffle_into(you(), hand_of(&Players::You)),
            Effect::Draw {
                player: you(),
                count: Amount::ThatMany,
            },
        ])),
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::SACRIFICE])).effect(&sequence(&[
            Effect::ShuffleTogether {
                players: each_player(),
                cards: hand_of(&Players::EachPlayer),
            },
            for_each_player(
                each_player(),
                &Effect::Draw {
                    player: that_player(),
                    count: Amount::ShuffledFor(Players::ThatPlayer),
                },
            ),
        ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::The(ReferenceNoun::Card))])])
    .card();
