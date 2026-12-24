// Generated from the card store by `just card header`: notes go below the end marker.
//! Stalking Bloodsucker {4}{B}{B}
//! Creature — Vampire, 4/4
//!
//! Flying
//! {1}{B}, Discard a card: This creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 7f064e219c8a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StalkingBloodsucker
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::discard(Filter::Any)])).effect(
            &modify(this(), &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn),
        ),
    ])
    .card();
