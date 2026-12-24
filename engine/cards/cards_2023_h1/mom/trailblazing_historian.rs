// Generated from the card store by `just card header`: notes go below the end marker.
//! Trailblazing Historian {1}{R}
//! Creature — Human Shaman, 1/3
//!
//! Haste
//! {T}: Another target creature gains haste until end of turn.
// End of the generated card header.
// Provisional (unread 162a9b614ed2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrailblazingHistorian
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ))])
    .card();
