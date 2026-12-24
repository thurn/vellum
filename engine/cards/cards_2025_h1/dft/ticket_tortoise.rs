// Generated from the card store by `just card header`: notes go below the end marker.
//! Ticket Tortoise {2}
//! Artifact Creature — Turtle, 3/1
//!
//! Defender
//! When this creature enters, if an opponent controls more lands than you, you create a Treasure
//! token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::TicketTortoise
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Most(
                Players::EachOpponent,
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ]))),
            ),
            Comparison::MoreThan,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))),
        ))
        .effect(&create_tokens(you(), &TREASURE, 1))])
    .card()
    .creating(&[&TREASURE]);
