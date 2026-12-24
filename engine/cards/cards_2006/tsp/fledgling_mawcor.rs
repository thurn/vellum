// Generated from the card store by `just card header`: notes go below the end marker.
//! Fledgling Mawcor {3}{U}
//! Creature — Beast, 2/2
//!
//! Flying
//! {T}: This creature deals 1 damage to any target.
//! Morph {U}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (unread aed4217c768f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FledglingMawcor
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{U}{U}")))])
    .card();
