// Generated from the card store by `just card header`: notes go below the end marker.
//! Fledgling Mawcor {3}{U}
//! Creature — Beast, 2/2
//!
//! Flying
//! {T}: This creature deals 1 damage to any target.
//! Morph {U}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Phase draft aed4217c768f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FledglingMawcor
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{U}{U}")))])
    .card();
