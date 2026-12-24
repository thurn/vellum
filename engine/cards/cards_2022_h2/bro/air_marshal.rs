// Generated from the card store by `just card header`: notes go below the end marker.
//! Air Marshal {1}{U}
//! Creature — Human Soldier, 2/1
//!
//! {3}: Target Soldier gains flying until end of turn.
// End of the generated card header.
// Provisional (unread d284946f48a2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AirMarshal
    .abilities(&[Ability::activated(Cost::mana(mana("{3}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Soldier),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
