// Generated from the card store by `just card header`: notes go below the end marker.
//! Patrol Signaler {1}{W}
//! Creature — Kithkin Soldier, 1/1
//!
//! {1}{W}, {Q}: Create a 1/1 white Kithkin Soldier creature token. ({Q} is the untap symbol.)
// End of the generated card header.
// Phase draft f1e867d8ea51: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Patrol Signaler
static KITHKIN_SOLDIER: CardDef = Token::KithkinSoldierToken.card();

pub static CARD: CardDef =
    Printed::PatrolSignaler
        .abilities(&[
            Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::UNTAP]))
                .effect(&create_tokens(you(), &KITHKIN_SOLDIER, 1)),
        ])
        .card()
        .creating(&[&KITHKIN_SOLDIER]);
