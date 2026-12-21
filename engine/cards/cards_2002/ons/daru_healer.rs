// Generated from the card store by `just card header`: notes go below the end marker.
//! Daru Healer {2}{W}
//! Creature — Human Cleric, 1/2
//!
//! {T}: Prevent the next 1 damage that would be dealt to any target this turn.
//! Morph {W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time
//! for its morph cost.)
// End of the generated card header.
// Phase draft 5464a2cce952: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::DaruHealer
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 1))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{W}")))])
    .card();
