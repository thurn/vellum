// Generated from the card store by `just card header`: notes go below the end marker.
//! Saber Ants {3}{G}
//! Creature — Insect, 2/3
//!
//! Whenever this creature is dealt damage, you may create that many 1/1 green Insect creature
//! tokens.
// End of the generated card header.
// Provisional (unread 37a3411112fe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Saber Ants
static INSECT: CardDef = Token::InsectToken.card();

pub static CARD: CardDef = Printed::SaberAnts
    .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&may(
        you(),
        &create_tokens_arriving(you(), &INSECT, Amount::Carried, Arrival::NONE),
    ))])
    .card()
    .creating(&[&INSECT]);
