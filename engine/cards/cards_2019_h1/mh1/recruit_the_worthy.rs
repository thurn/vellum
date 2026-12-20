// Generated from the card store by `just card header`: notes go below the end marker.
//! Recruit the Worthy {W}
//! Instant
//!
//! Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into
//! your hand as it resolves.)
//! Create a 1/1 white Soldier creature token.
// End of the generated card header.
// Phase draft 4c9d2555f5d1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Recruit the Worthy
static SOLDIER: CardDef = Token::SoldierTokenW11.card();

pub static CARD: CardDef = Printed::RecruitTheWorthy
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &SOLDIER, 1))])
    .casting(&[CastingOption::Buyback(mana("{3}"))])
    .card()
    .creating(&[&SOLDIER]);
