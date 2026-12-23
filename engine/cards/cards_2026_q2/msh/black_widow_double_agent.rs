// Generated from the card store by `just card header`: notes go below the end marker.
//! Black Widow, Double Agent {1}{W}{B}
//! Legendary Creature — Human Hero Villain, 3/2
//!
//! Deathtouch
//! Whenever a creature you control attacks alone, it gains first strike and menace until end of
//! turn. (It can't be blocked except by two or more creatures.)
// End of the generated card header.
// Phase draft 1d78cd1d3850: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::attacks_alone(
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
    Players::You,
);

pub static CARD: CardDef = Printed::BlackWidowDoubleAgent
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        that_card(),
        &[Modification::AddKeywords(
            Keywords::FIRST_STRIKE.union(Keywords::MENACE),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
