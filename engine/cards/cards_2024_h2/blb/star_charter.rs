// Generated from the card store by `just card header`: notes go below the end marker.
//! Star Charter {3}{W}
//! Creature — Bat Cleric, 3/1
//!
//! Flying
//! At the beginning of your end step, if you gained or lost life this turn, look at the top four
//! cards of your library. You may reveal a creature card with power 3 or less from among them and
//! put it into your hand. Put the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StarCharter
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Any(&[
                Condition::GainedLifeThisTurn(Players::You),
                Condition::LostLifeThisTurn(Players::You),
            ]))
            .effect(&dig(
                you(),
                4,
                Taken::Choose(&may_reveal_into_hand(Filter::All(&[
                    creature(),
                    power_at_most(3),
                ]))),
                LibraryOrder::Random,
            )),
    ])
    .card();
