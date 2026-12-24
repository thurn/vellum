// Generated from the card store by `just card header`: notes go below the end marker.
//! Harvesttide Sentry {1}{G}
//! Creature — Human Warrior, 3/1
//!
//! Coven — At the beginning of combat on your turn, if you control three or more creatures with
//! different powers, this creature can't be blocked by creatures with power 2 or less this turn.
// End of the generated card header.
// Provisional (unread f0ccfdcd2fc2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarvesttideSentry
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Distinct(
                    Quality::Power,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                ),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .coven()
            .effect(&change_rule(
                &blocked_by(this(), BlockedBy::Matching(&power_at_most(2))),
                Duration::EndOfTurn,
            )),
    ])
    .card();
