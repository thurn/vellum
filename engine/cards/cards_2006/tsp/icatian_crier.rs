// Generated from the card store by `just card header`: notes go below the end marker.
//! Icatian Crier {2}{W}
//! Creature — Human Spellshaper, 1/1
//!
//! {1}{W}, {T}, Discard a card: Create two 1/1 white Citizen creature tokens.
// End of the generated card header.
// Phase draft aefc958aa660: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Icatian Crier
static CITIZEN: CardDef = Token::CitizenToken.card();

pub static CARD: CardDef = Printed::IcatianCrier
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{W}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .effect(&create_tokens(you(), &CITIZEN, 2))])
    .card()
    .creating(&[&CITIZEN]);
