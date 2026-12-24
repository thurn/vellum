// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Trooper {3}{W}
//! Creature — Bird Soldier, 1/1
//!
//! Flying
//! {2}{W}, Discard a card: This creature gets +1/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 63efc00fb921, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenTrooper
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::discard(Filter::Any)])).effect(
            &modify(this(), &[Modification::ModifyPt(1, 2)], Duration::EndOfTurn),
        ),
    ])
    .card();
