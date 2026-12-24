// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghostly Pilferer {1}{U}
//! Creature — Spirit Rogue, 2/1
//!
//! Whenever this creature becomes untapped, you may pay {2}. If you do, draw a card.
//! Whenever an opponent casts a spell from anywhere other than their hand, draw a card.
//! Discard a card: This creature can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 78ba39003f21, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhostlyPilferer
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_UNTAPPED).effect(&sequence(&[
            may_pay(you(), mana("{2}")),
            if_then(if_you_do(), &draw(you(), 1)),
        ])),
        Ability::triggered(
            &const { Trigger::casts_outside_hand(Players::EachOpponent, Filter::Any) },
        )
        .effect(&draw(you(), 1)),
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)])).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
    ])
    .card();
