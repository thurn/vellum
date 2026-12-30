// Generated from the card store by `just card header`: notes go below the end marker.
//! Sycorax Commander {2}{B}{R}
//! Creature — Alien Soldier, 4/2
//!
//! First strike, haste
//! Sanctified Rules of Combat — When this creature enters, each opponent faces a villainous choice
//! — That opponent discards all the cards in their hand, then draws that many cards minus one, or
//! this creature deals damage to that player equal to the number of cards in their hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
/// The cards in the hand of the player who faces the choice.
const THEIR_HAND: Objects = hand_of(&Players::ThatPlayer);

pub static CARD: CardDef = Printed::SycoraxCommander
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::HASTE))
    .abilities(&[when_enters(&for_each_player(
        each_opponent(),
        &villainous_choice(
            that_player(),
            &[
                sequence(&[
                    discard_cards(THEIR_HAND),
                    Effect::Draw {
                        player: that_player(),
                        count: Amount::Difference(&Amount::ThatMany, &Amount::Fixed(1)),
                    },
                ]),
                Effect::DealDamage {
                    to: Recipients::Players(Players::ThatPlayer),
                    amount: Amount::Count(&THEIR_HAND),
                },
            ],
        ),
    ))])
    .flavor_words(&[FlavorWord::new(0, "Sanctified Rules of Combat")])
    .card();
