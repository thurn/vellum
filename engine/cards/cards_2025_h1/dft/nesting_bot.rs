// Generated from the card store by `just card header`: notes go below the end marker.
//! Nesting Bot {W}
//! Artifact Creature — Robot, 1/1
//!
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! When this creature dies, create a 1/1 colorless Servo artifact creature token.
//! Max speed — This creature gets +1/+0.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static SERVO: CardDef = Token::ServoToken.card();

pub static CARD: CardDef = Printed::NestingBot
    .abilities(&[
        Ability::start_your_engines(),
        Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &SERVO, 1)),
        Ability::max_speed(Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        })),
    ])
    .card()
    .creating(&[&SERVO]);
