// Generated from the card store by `just card header`: notes go below the end marker.
//! Pitiless Pontiff {W}{B}
//! Creature — Vampire Cleric, 2/2
//!
//! {1}, Sacrifice another creature: This creature gains deathtouch and indestructible until end of
//! turn. (Damage and effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Phase draft 806625e1b709: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PitilessPontiff
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
    ))
    .effect(&modify(
        this(),
        &[Modification::AddKeywords(
            Keywords::DEATHTOUCH.union(Keywords::INDESTRUCTIBLE),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
