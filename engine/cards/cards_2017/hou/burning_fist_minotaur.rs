// Generated from the card store by `just card header`: notes go below the end marker.
//! Burning-Fist Minotaur {1}{R}
//! Creature — Minotaur Wizard, 2/1
//!
//! First strike
//! {1}{R}, Discard a card: This creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread a2f743f0d989, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurningFistMinotaur
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::discard(Filter::Any)])).effect(
            &modify(this(), &[Modification::ModifyPt(2, 0)], Duration::EndOfTurn),
        ),
    ])
    .card();
