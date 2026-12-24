// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenous Robots {1}{R}
//! Artifact Creature — Robot, 2/1
//!
//! Whenever you cast an artifact spell, create a 1/1 colorless Robot artifact creature token.
//! {R}, {T}: Creature tokens you control gain haste until end of turn.
// End of the generated card header.
// Provisional (unread eaaba2eda4d6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ravenous Robots
static ROBOT: CardDef = Token::RobotToken.card();

pub static CARD: CardDef = Printed::RavenousRobots
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&create_tokens(you(), &ROBOT, 1)),
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP])).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Token,
            ])),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&ROBOT]);
