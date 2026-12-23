// Generated from the card store by `just card header`: notes go below the end marker.
//! Thraben Standard Bearer {W}
//! Creature — Human Soldier, 1/1
//!
//! {1}{W}, {T}, Discard a card: Create a 1/1 white Human Soldier creature token.
// End of the generated card header.
// Phase draft b04fac68f145: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Thraben Standard Bearer
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::ThrabenStandardBearer
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{W}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .effect(&create_tokens(you(), &HUMAN_SOLDIER, 1))])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
