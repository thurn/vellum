// Generated from the card store by `just card header`: notes go below the end marker.
//! Cenn's Enlistment {3}{W}
//! Sorcery
//!
//! Create two 1/1 white Kithkin Soldier creature tokens.
//! Retrace (You may cast this card from your graveyard by discarding a land card in addition to
//! paying its other costs.)
// End of the generated card header.
// Phase draft 4fd23f291c80: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Cenn's Enlistment
static KITHKIN_SOLDIER: CardDef = Token::KithkinSoldierToken.card();

pub static CARD: CardDef = Printed::CennsEnlistment
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &KITHKIN_SOLDIER, 2))])
    .casting(&[CastingOption::Retrace])
    .card()
    .creating(&[&KITHKIN_SOLDIER]);
