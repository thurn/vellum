// Generated from the card store by `just card header`: notes go below the end marker.
//! Baneslayer Angel {3}{W}{W}
//! Creature — Angel, 5/5
//!
//! Flying, first strike, lifelink, protection from Demons and from Dragons
// End of the generated card header.
// Provisional (unread 19533384845f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BaneslayerAngel
    .keywords(
        Keywords::FIRST_STRIKE
            .union(Keywords::FLYING)
            .union(Keywords::LIFELINK),
    )
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[
            Modification::AddProtection(Protection::From(SourceClass::Subtype(Subtype::Demon))),
            Modification::AddProtection(Protection::From(SourceClass::Subtype(Subtype::Dragon))),
        ],
    })])
    .card();
