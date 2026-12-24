// Generated from the card store by `just card header`: notes go below the end marker.
//! Merciless Eternal {2}{B}
//! Creature — Zombie Cleric, 2/2
//!
//! Afflict 2 (Whenever this creature becomes blocked, defending player loses 2 life.)
//! {2}{B}, Discard a card: This creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 342e9ddbf398, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MercilessEternal
    .abilities(&[
        Ability::afflict(2),
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::discard(Filter::Any)])).effect(
            &modify(this(), &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn),
        ),
    ])
    .card();
