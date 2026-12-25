// Generated from the card store by `just card header`: notes go below the end marker.
//! Lost to Legend {W}{W}
//! Instant
//!
//! Put target nonland historic permanent into its owner's library fourth from the top. (Artifacts,
//! legendaries, and Sagas are historic.)
// End of the generated card header.
// Provisional (unread 792c231274b8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LostToLegend
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Not(&Filter::Types(Types::LAND)), Filter::Historic]),
        ))
        .effect(&put_into_library(target(), LibraryPosition::FromTop(4)))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
