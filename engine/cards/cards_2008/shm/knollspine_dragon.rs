// Generated from the card store by `just card header`: notes go below the end marker.
//! Knollspine Dragon {5}{R}{R}
//! Creature — Dragon, 7/5
//!
//! Flying
//! When this creature enters, you may discard your hand and draw cards equal to the damage dealt to
//! target opponent this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnollspineDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&may(
            you(),
            &sequence(&[
                Effect::Discard {
                    player: you(),
                    count: Amount::Count(&hand_of(&Players::You)),
                },
                Effect::Draw {
                    player: you(),
                    count: Amount::Tally(target_player(), Tally::DamageTaken, Span::ThisTurn),
                },
            ]),
        ))])
    .card();
