// Generated from the card store by `just card header`: notes go below the end marker.
//! Dovin's Dismissal {2}{W}{U}
//! Instant
//!
//! Put up to one target tapped creature on top of its owner's library. You may search your library
//! and/or graveyard for a card named Dovin, Architect of Law, reveal it, and put it into your hand.
//! If you search your library this way, shuffle.
// End of the generated card header.
// Provisional (unread 21a3a93249a9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DovinsDismissal
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::Stop, vellum_card::Join::And])
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
        ))
        .effect(&sequence(&[
            put_into_library(target(), LibraryPosition::Top),
            may(
                you(),
                &Effect::SearchZones {
                    searcher: Players::You,
                    owner: &Players::You,
                    zones: &[Zone::Library, Zone::Graveyard],
                    filter: Filter::Named("Dovin, Architect of Law"),
                    count: Amount::Fixed(1),
                    found: Found::RevealToHand,
                    either: true,
                },
            ),
        ]))])
    .card();
