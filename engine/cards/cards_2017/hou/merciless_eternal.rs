// Generated from the card store by `just card header`: notes go below the end marker.
//! Merciless Eternal {2}{B}
//! Creature — Zombie Cleric, 2/2
//!
//! Afflict 2 (Whenever this creature becomes blocked, defending player loses 2 life.)
//! {2}{B}, Discard a card: This creature gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft 342e9ddbf398: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MercilessEternal
    .abilities(&[
        Ability::afflict(2),
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::discard(Filter::Any)])).effect(
            &modify(this(), &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn),
        ),
    ])
    .card();
