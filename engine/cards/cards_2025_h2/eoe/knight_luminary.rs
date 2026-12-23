// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight Luminary {3}{W}
//! Creature — Human Knight, 3/2
//!
//! When this creature enters, create a 1/1 white Human Soldier creature token.
//! Warp {1}{W} (You may cast this card from your hand for its warp cost. Exile this creature at the
//! beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Phase draft ae409010c47f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Knight Luminary
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::KnightLuminary
    .abilities(&[when_enters(&create_tokens(you(), &HUMAN_SOLDIER, 1))])
    .casting(&[CastingOption::warp(mana("{1}{W}"))])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
