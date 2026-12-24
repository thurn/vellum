// Generated from the card store by `just card header`: notes go below the end marker.
//! Flying Carpet {4}
//! Artifact
//!
//! {2}, {T}: Target creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread b859634b7b08, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlyingCarpet
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ))],
    )
    .card();
