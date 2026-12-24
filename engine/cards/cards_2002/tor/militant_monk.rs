// Generated from the card store by `just card header`: notes go below the end marker.
//! Militant Monk {1}{W}{W}
//! Creature — Human Monk Cleric, 2/1
//!
//! Vigilance
//! {T}: Prevent the next 1 damage that would be dealt to any target this turn.
// End of the generated card header.
// Provisional (unread f78728d20488, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::MilitantMonk
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 1))])
    .card();
