// Generated from the card store by `just card header`: notes go below the end marker.
//! Ultron, Unlimited {1}{U}{B}
//! Legendary Artifact Creature — Robot Villain, 2/2
//!
//! Flying
//! Whenever Ultron attacks, he connives. (Draw a card, then discard a card. If you discarded a
//! nonland card, put a +1/+1 counter on this creature.)
//! Whenever a creature you control connives, you may pay {1}. If you do, create a 2/2 colorless
//! Robot Villain artifact creature token.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ultron, Unlimited
static ROBOT_VILLAIN: CardDef = Token::RobotVillainToken.card();

pub static CARD: CardDef = Printed::UltronUnlimited
    .keywords(Keywords::FLYING)
    .abilities(&[
        whenever_attacks(&connives(this())),
        Ability::triggered(&Trigger::connives(vellum_card::Subject::A(
            creature_you_control(),
        )))
        .effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_then(if_you_do(), &create_tokens(you(), &ROBOT_VILLAIN, 1)),
        ])),
    ])
    .card()
    .creating(&[&ROBOT_VILLAIN]);
