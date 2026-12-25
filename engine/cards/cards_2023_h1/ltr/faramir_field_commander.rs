// Generated from the card store by `just card header`: notes go below the end marker.
//! Faramir, Field Commander {3}{W}
//! Legendary Creature — Human Soldier, 3/3
//!
//! At the beginning of your end step, if a creature died under your control this turn, draw a card.
//! Whenever the Ring tempts you, if you chose a creature other than Faramir as your Ring-bearer,
//! create a 1/1 white Human Soldier creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::FaramirFieldCommander
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&draw(you(), 1)),
        Ability::triggered(&const { Trigger::ring_tempts(Players::You) })
            .only_if(&Condition::ChoseOtherRingBearer)
            .effect(&create_tokens(you(), &HUMAN_SOLDIER, 1)),
    ])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
