// Generated from the card store by `just card header`: notes go below the end marker.
//! Countless Gears Renegade {1}{W}
//! Creature — Dwarf Artificer, 2/2
//!
//! Revolt — When this creature enters, if a permanent left the battlefield under your control this
//! turn, create a 1/1 colorless Servo artifact creature token.
// End of the generated card header.
// Provisional (unread 1ec969099403, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Countless Gears Renegade
static SERVO: CardDef = Token::ServoToken.card();

pub static CARD: CardDef = Printed::CountlessGearsRenegade
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::PermanentsLeft, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .revolt()
        .effect(&create_tokens(you(), &SERVO, 1))])
    .card()
    .creating(&[&SERVO]);
