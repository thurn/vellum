// Generated from the card store by `just card header`: notes go below the end marker.
//! Manabond {G}
//! Enchantment
//!
//! At the beginning of your end step, you may reveal your hand and put all land cards from it onto
//! the battlefield. If you do, discard your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Manabond
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&may(
            you(),
            &sequence(&[
                Effect::Reveal(hand_of(&you())),
                put_onto_battlefield(&onto_battlefield(cards_in(
                    Zone::Hand,
                    &Players::You,
                    Filter::Types(Types::LAND),
                ))),
                discard_cards(hand_of(&you())),
            ]),
        )),
    ])
    .card();
