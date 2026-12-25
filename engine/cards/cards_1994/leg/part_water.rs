// Generated from the card store by `just card header`: notes go below the end marker.
//! Part Water {X}{X}{U}
//! Sorcery
//!
//! X target creatures gain islandwalk until end of turn. (They can't be blocked as long as
//! defending player controls an Island.)
// End of the generated card header.
// Provisional (unread c6318a18fd7c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PartWater
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::ISLANDWALK)],
            Duration::EndOfTurn,
        ))])
    .card();
