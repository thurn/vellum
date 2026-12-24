// Generated from the card store by `just card header`: notes go below the end marker.
//! Narset, Jeskai Waymaster {U}{R}{W}
//! Legendary Creature — Human Monk, 3/4
//!
//! At the beginning of your end step, you may discard your hand. If you do, draw cards equal to the
//! number of spells you've cast this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NarsetJeskaiWaymaster
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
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
                    count: Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn),
                },
            ),
        ])),
    ])
    .card();
