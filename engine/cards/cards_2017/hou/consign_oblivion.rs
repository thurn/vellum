// Generated from the card store by `just card header`: notes go below the end marker.
//! Consign {1}{U}
//! Instant
//!
//! Return target nonland permanent to its owner's hand.
//!
//! Oblivion {4}{B}
//! Sorcery
//!
//! Aftermath (Cast this spell only from your graveyard. Then exile it.)
//! Target opponent discards two cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ConsignOblivion,
    PrintedShape::Consign,
    &[
        Printed::Consign.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&return_to_hand(target()))]),
        Printed::Oblivion
            .abilities(&[Ability::spell()
                .target(&TargetSpec::opponent())
                .effect(&discard(target_player(), 2))])
            .casting(&[CastingOption::Aftermath]),
    ],
);
