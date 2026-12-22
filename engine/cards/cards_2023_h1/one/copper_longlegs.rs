// Generated from the card store by `just card header`: notes go below the end marker.
//! Copper Longlegs {1}{G}
//! Creature — Phyrexian Spider, 1/3
//!
//! Reach
//! {1}{G}, Sacrifice this creature: Proliferate. (Choose any number of permanents and/or players,
//! then give each another counter of each kind already there.)
// End of the generated card header.
// Phase draft 6da1a2cef6bf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CopperLonglegs
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::SACRIFICE]))
            .effect(&Effect::Proliferate),
    ])
    .card();
