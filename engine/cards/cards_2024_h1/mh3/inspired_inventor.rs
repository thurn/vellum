// Generated from the card store by `just card header`: notes go below the end marker.
//! Inspired Inventor {2}{W}
//! Creature — Human Artificer, 2/2
//!
//! When this creature enters, choose one —
//! • You get {E}{E}{E} (three energy counters).
//! • Put a +1/+1 counter on target creature.
//! • Create a 1/1 colorless Servo artifact creature token.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Inspired Inventor
static SERVO: CardDef = Token::ServoToken.card();

pub static CARD: CardDef = Printed::InspiredInventor
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(&add_player_counters(you(), CounterKind::Energy, 3), &[]),
            Mode::new(
                &add_counters(target(), CounterKind::PlusOne, 1),
                &[TargetSpec::creature()],
            ),
            Mode::new(&create_tokens(you(), &SERVO, 1), &[]),
        ])),
    ])
    .card()
    .creating(&[&SERVO]);
