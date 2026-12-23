// Generated from the card store by `just card header`: notes go below the end marker.
//! Kavaron Harrier {R}
//! Artifact Creature — Robot Soldier, 2/1
//!
//! Whenever this creature attacks, you may pay {2}. If you do, create a 2/2 colorless Robot
//! artifact creature token that's tapped and attacking. Sacrifice that token at end of combat.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static ROBOT: CardDef = Token::RobotTokenC22.card();

pub static CARD: CardDef = Printed::KavaronHarrier
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
            may_pay(you(), mana("{2}")),
            if_then(
                if_you_do(),
                &sequence(&[
                    create_attacking_tokens(Players::You, &ROBOT, 1, Players::EachOpponent),
                    delay_with(1, those()),
                ]),
            ),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card()
    .creating(&[&ROBOT]);
