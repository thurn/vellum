// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanctum Spirit {3}{W}
//! Creature — Spirit, 3/2
//!
//! Lifelink
//! Discard a historic card: This creature gains indestructible until end of turn. (Artifacts,
//! legendaries, and Sagas are historic.)
// End of the generated card header.
// Provisional (unread 1d3328144195, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SanctumSpirit
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Historic)])).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
