// Generated from the card store by `just card header`: notes go below the end marker.
//! Robber Fly {2}{R}
//! Creature — Insect, 1/1
//!
//! Flying
//! Whenever this creature becomes blocked, defending player discards all the cards in their hand,
//! then draws that many cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;


pub static CARD: CardDef = Printed::RobberFly
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&sequence(&[
            discard_cards(hand_of(&Players::DefendingPlayer)),
            Effect::Draw {
                player: Players::DefendingPlayer,
                count: Amount::DiscardedThisWayBy(Players::DefendingPlayer),
            },
        ])),
    ])
    .card();
