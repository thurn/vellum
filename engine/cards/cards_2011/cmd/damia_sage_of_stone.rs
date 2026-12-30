// Generated from the card store by `just card header`: notes go below the end marker.
//! Damia, Sage of Stone {4}{B}{G}{U}
//! Legendary Creature — Gorgon Wizard, 4/4
//!
//! Deathtouch
//! Skip your draw step.
//! At the beginning of your upkeep, if you have fewer than seven cards in hand, draw cards equal to
//! the difference.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The cards in your hand.
const HAND: Amount = Amount::Count(&hand_of(&Players::You));

pub static CARD: CardDef = Printed::DamiaSageOfStone
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TakeStep(TurnStep::Draw),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                HAND,
                Comparison::LessThan,
                Amount::Fixed(7),
            ))
            .effect(&Effect::Draw {
                player: you(),
                count: Amount::Difference(&Amount::Fixed(7), &HAND),
            }),
    ])
    .card();
