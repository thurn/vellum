// Generated from the card store by `just card header`: notes go below the end marker.
//! Fyndhorn Bow {2}
//! Artifact
//!
//! {3}, {T}: Target creature gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 17d7dbb9795a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FyndhornBow
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                Duration::EndOfTurn,
            ))],
    )
    .card();
