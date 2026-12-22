// Generated from the card store by `just card header`: notes go below the end marker.
//! Broodhatch Nantuko {1}{G}
//! Creature — Insect Druid, 1/1
//!
//! Whenever this creature is dealt damage, you may create that many 1/1 green Insect creature
//! tokens.
//! Morph {2}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Phase draft e240ac0157a7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Broodhatch Nantuko
static INSECT: CardDef = Token::InsectToken.card();

pub static CARD: CardDef = Printed::BroodhatchNantuko
    .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&may(
        you(),
        &create_tokens_arriving(you(), &INSECT, Amount::Carried, Arrival::NONE),
    ))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{G}")))])
    .card()
    .creating(&[&INSECT]);
