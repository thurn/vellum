// Generated from the card store by `just card header`: notes go below the end marker.
//! Duskmantle Seer {2}{U}{B}
//! Creature — Vampire Wizard, 4/4
//!
//! Flying
//! At the beginning of your upkeep, each player reveals the top card of their library, loses life
//! equal to that card's mana value, then puts it into their hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuskmantleSeer
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
            &for_each_player(
                each_player(),
                &sequence(&[
                    reveal(top_of_library(&that_player(), 1)),
                    return_to_hand(those()),
                    Effect::LoseLife {
                        player: that_player(),
                        amount: Amount::ManaValue(those()),
                    },
                ]),
            ),
        ),
    ])
    .card();
