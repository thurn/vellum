// Generated from the card store by `just card header`: notes go below the end marker.
//! Complaints Clerk {3}{W}
//! Creature — Sloth Beast Employee, 3/3
//!
//! When this creature enters, open an Attraction. (Put the top card of your Attraction deck onto
//! the battlefield.)
//! Whenever you roll a 1, create a 1/1 white Clown Robot artifact creature token.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CLOWN_ROBOT: CardDef = Token::ClownRobotToken.card();

pub static CARD: CardDef = Printed::ComplaintsClerk
    .abilities(&[
        when_enters(&open_attractions(you(), 1)),
        Ability::triggered(&Trigger::rolled_value(Players::You, 1)).effect(&create_tokens(
            you(),
            &CLOWN_ROBOT,
            1,
        )),
    ])
    .card()
    .creating(&[&CLOWN_ROBOT]);
