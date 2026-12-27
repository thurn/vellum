// Generated from the card store by `just card header`: notes go below the end marker.
//! Outwit {U}
//! Instant
//!
//! Counter target spell that targets a player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Outwit
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Targets {
                what: &Recipients::Players(Players::EachPlayer),
                only: false,
            },
        ))
        .effect(&counter(target()))])
    .card();
