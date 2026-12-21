// Generated from the card store by `just card header`: notes go below the end marker.
//! Survivor of Korlis {W}
//! Creature — Human Soldier, 1/1
//!
//! First strike
//! {1}{W}, Exile this card from your graveyard: Scry 2.
// End of the generated card header.
// Phase draft 6ff63f9c5c9d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurvivorOfKorlis
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{W}"),
        &[CostPart::This(CostAction::Exile)],
    ))
    .in_graveyard()
    .effect(&scry(you(), 2))])
    .card();
