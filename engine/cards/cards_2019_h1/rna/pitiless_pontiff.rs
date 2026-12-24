// Generated from the card store by `just card header`: notes go below the end marker.
//! Pitiless Pontiff {W}{B}
//! Creature — Vampire Cleric, 2/2
//!
//! {1}, Sacrifice another creature: This creature gains deathtouch and indestructible until end of
//! turn. (Damage and effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (unread 806625e1b709, rulings, ui): `just set debt` says what is left to settle.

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
