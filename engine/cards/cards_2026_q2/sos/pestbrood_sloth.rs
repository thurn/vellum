// Generated from the card store by `just card header`: notes go below the end marker.
//! Pestbrood Sloth {3}{G}
//! Creature — Plant Sloth, 4/4
//!
//! Reach
//! When this creature dies, create two 1/1 black and green Pest creature tokens with "Whenever this
//! token attacks, you gain 1 life."
// End of the generated card header.
// Provisional (unread 25961e51767b, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Pestbrood Sloth
static PEST: CardDef = Token::PestToken
    .abilities(&[whenever_attacks(&gain_life(you(), 1))])
    .card();

pub static CARD: CardDef = Printed::PestbroodSloth
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &PEST, 2))])
    .card()
    .creating(&[&PEST]);
