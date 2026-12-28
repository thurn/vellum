// Generated from the card store by `just card header`: notes go below the end marker.
//! Ultimate Nullification {4}{W}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a legendary creature.
//! Exile all creatures and graveyards. Put Ultimate Nullification on the bottom of its owner's
//! library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UltimateNullification
    .additional_cost(&[CostPart::sacrifice(Filter::All(&[
        creature(),
        Filter::Supertypes(Supertypes::LEGENDARY),
    ]))])
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(Objects::And(
            &permanents(creature()),
            &Objects::All {
                zone: Zone::Graveyard,
                filter: Filter::Any,
            },
        )),
        put_into_library(this(), LibraryPosition::Bottom),
    ]))])
    .card();
