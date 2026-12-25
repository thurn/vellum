// Generated from the card store by `just card header`: notes go below the end marker.
//! Retraction Helix {U}
//! Instant
//!
//! Until end of turn, target creature gains "{T}: Return target nonland permanent to its owner's
//! hand."
// End of the generated card header.
// Provisional (unread 66e46dd1ae1a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RetractionHelix
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::grant(0)],
            Duration::EndOfTurn,
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&return_to_hand(target()))])
    .card();
