// Generated from the card store by `just card header`: notes go below the end marker.
//! Nested Shambler {B}
//! Creature — Zombie, 1/1
//!
//! When this creature dies, create X tapped 1/1 green Squirrel creature tokens, where X is this
//! creature's power.
// End of the generated card header.
// Provisional (unread 958cad7331f4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Nested Shambler
static SQUIRREL: CardDef = Token::SquirrelToken.card();

pub static CARD: CardDef = Printed::NestedShambler
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .where_x()
        .effect(&create_tokens_arriving(
            you(),
            &SQUIRREL,
            Amount::Power(Objects::This),
            Arrival::TAPPED,
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card()
    .creating(&[&SQUIRREL]);
