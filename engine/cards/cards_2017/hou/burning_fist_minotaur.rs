// Generated from the card store by `just card header`: notes go below the end marker.
//! Burning-Fist Minotaur {1}{R}
//! Creature — Minotaur Wizard, 2/1
//!
//! First strike
//! {1}{R}, Discard a card: This creature gets +2/+0 until end of turn.
// End of the generated card header.
// Phase draft a2f743f0d989: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurningFistMinotaur
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::discard(Filter::Any)])).effect(
            &modify(this(), &[Modification::ModifyPt(2, 0)], Duration::EndOfTurn),
        ),
    ])
    .card();
