// Generated from the card store by `just card header`: notes go below the end marker.
//! Professor of Zoomancy {3}{G}
//! Creature — Bear Druid, 4/3
//!
//! When this creature enters, create a 1/1 black and green Pest creature token with "When this
//! token dies, you gain 1 life."
// End of the generated card header.
// Provisional (unread 997558277efd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Professor of Zoomancy
static PEST: CardDef = Token::PestToken
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 1))])
    .card();

pub static CARD: CardDef = Printed::ProfessorOfZoomancy
    .abilities(&[when_enters(&create_tokens(you(), &PEST, 1))])
    .card()
    .creating(&[&PEST]);
