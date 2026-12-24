// Generated from the card store by `just card header`: notes go below the end marker.
//! Safehold Sentry {1}{W}
//! Creature — Elf Warrior, 2/2
//!
//! {2}{W}, {Q}: This creature gets +0/+2 until end of turn. ({Q} is the untap symbol.)
// End of the generated card header.
// Provisional (unread 2969a5b08d29, rulings, ui): `just set debt` says what is left to settle.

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
