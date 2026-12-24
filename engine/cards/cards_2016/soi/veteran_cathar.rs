// Generated from the card store by `just card header`: notes go below the end marker.
//! Veteran Cathar {1}{G}
//! Creature — Human Soldier, 2/2
//!
//! {3}{W}: Target Human gains double strike until end of turn.
// End of the generated card header.
// Provisional (unread 2a3a8a983267, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VeteranCathar
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{W}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Human),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
            Duration::EndOfTurn,
        ))])
    .card();
