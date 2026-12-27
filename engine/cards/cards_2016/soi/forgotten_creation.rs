// Generated from the card store by `just card header`: notes go below the end marker.
//! Forgotten Creation {3}{U}
//! Creature — Zombie Horror, 3/3
//!
//! Skulk (This creature can't be blocked by creatures with greater power.)
//! At the beginning of your upkeep, you may discard all the cards in your hand. If you do, draw
//! that many cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForgottenCreation
    .keywords(Keywords::SKULK)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may(
                you(),
                &Effect::Discard {
                    player: you(),
                    count: Amount::Count(&hand_of(&Players::You)),
                },
            ),
            if_then(
                Condition::Did,
                &Effect::Draw {
                    player: you(),
                    count: Amount::ThatMany,
                },
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::The(ReferenceNoun::Card))])])
    .card();
