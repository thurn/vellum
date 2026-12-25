// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Curator {1}{W}
//! Creature — Angel Spirit, 1/1
//!
//! Flying, protection from artifacts
// End of the generated card header.
// Provisional (unread efcf29d218b4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelicCurator
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::From(
            &Filter::Types(Types::ARTIFACT),
        ))],
    })])
    .card();
