// Generated from the card store by `just card header`: notes go below the end marker.
//! Proctor's Gaze {2}{G}{U}
//! Instant
//!
//! Return up to one target nonland permanent to its owner's hand. Search your library for a basic
//! land card, put it onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread fdfcae13eb01, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProctorsGaze
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::OntoBattlefieldTapped,
            ),
        ]))])
    .card();
