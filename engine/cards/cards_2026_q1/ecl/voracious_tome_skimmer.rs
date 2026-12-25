// Generated from the card store by `just card header`: notes go below the end marker.
//! Voracious Tome-Skimmer {U/B}{U/B}{U/B}
//! Creature — Faerie Rogue, 2/3
//!
//! Flying
//! Whenever you cast a spell during an opponent's turn, you may pay 1 life. If you do, draw a card.
// End of the generated card header.
// Provisional (unread bfe53ed512d2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoraciousTomeSkimmer
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .triggers_while(&Condition::TurnOf(Players::EachOpponent))
            .effect(&sequence(&[
                may_pay_cost(you(), Cost::of(ManaCost::NONE, &[CostPart::Life(1)])),
                if_then(if_you_do(), &draw(you(), 1)),
            ])),
    ])
    .card();
