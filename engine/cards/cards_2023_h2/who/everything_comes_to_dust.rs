// Generated from the card store by `just card header`: notes go below the end marker.
//! Everything Comes to Dust {7}{W}{W}{W}
//! Sorcery
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Exile all creatures except those that share a creature type with a creature that convoked this
//! spell, all artifacts, and all enchantments.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "All creatures except those that share a creature type with a creature that convoked this
/// spell, all artifacts, and all enchantments".
const EXILED: Filter = Filter::AnyOf(&[
    Filter::All(&[
        creature(),
        Filter::Not(&Filter::SharesCreatureTypeWithObjects(&Objects::Convoked)),
    ]),
    Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
]);

pub static CARD: CardDef = Printed::EverythingComesToDust
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell().effect(&exile(permanents(EXILED)))])
    .card();
