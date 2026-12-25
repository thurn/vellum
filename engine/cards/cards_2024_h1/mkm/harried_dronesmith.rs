// Generated from the card store by `just card header`: notes go below the end marker.
//! Harried Dronesmith {3}{R}
//! Creature — Human Artificer, 2/3
//!
//! At the beginning of combat on your turn, create a 1/1 colorless Thopter artifact creature token
//! with flying. It gains haste until end of turn. Sacrifice it at the beginning of your next end
//! step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static THOPTER: CardDef = Token::ThopterTokenC11.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::HarriedDronesmith
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                create_tokens(you(), &THOPTER, 1),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
                delay_with(1, those()),
            ]),
        ),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card()
    .creating(&[&THOPTER]);
