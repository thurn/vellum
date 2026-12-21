// Generated from the card store by `just card header`: notes go below the end marker.
//! Safehold Sentry {1}{W}
//! Creature — Elf Warrior, 2/2
//!
//! {2}{W}, {Q}: This creature gets +0/+2 until end of turn. ({Q} is the untap symbol.)
// End of the generated card header.
// Phase draft 2969a5b08d29: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SafeholdSentry
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::UNTAP])).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
