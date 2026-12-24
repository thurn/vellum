// Generated from the card store by `just card header`: notes go below the end marker.
//! Cogworker's Puzzleknot {2}
//! Artifact
//!
//! When this artifact enters, create a 1/1 colorless Servo artifact creature token.
//! {1}{W}, Sacrifice this artifact: Create a 1/1 colorless Servo artifact creature token.
// End of the generated card header.
// Provisional (unread 8c0c0d95273f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Cogworker's Puzzleknot
static SERVO: CardDef = Token::ServoToken.card();

pub static CARD: CardDef = Printed::CogworkersPuzzleknot
    .abilities(&[
        when_enters(&create_tokens(you(), &SERVO, 1)),
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::SACRIFICE]))
            .effect(&create_tokens(you(), &SERVO, 1)),
    ])
    .card()
    .creating(&[&SERVO]);
