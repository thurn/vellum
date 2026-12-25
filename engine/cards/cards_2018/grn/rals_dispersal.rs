// Generated from the card store by `just card header`: notes go below the end marker.
//! Ral's Dispersal {3}{U}{U}
//! Instant
//!
//! Return target creature to its owner's hand. You may search your library and/or graveyard for a
//! card named Ral, Caller of Storms, reveal it, and put it into your hand. If you search your
//! library this way, shuffle.
// End of the generated card header.
// Provisional (unread 28eab37b916e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RalsDispersal
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::Stop, vellum_card::Join::And])
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            return_to_hand(target()),
            may(
                you(),
                &Effect::SearchZones {
                    searcher: Players::You,
                    owner: &Players::You,
                    zones: &[Zone::Library, Zone::Graveyard],
                    filter: Filter::Named("Ral, Caller of Storms"),
                    count: Amount::Fixed(1),
                    found: Found::RevealToHand,
                    either: true,
                },
            ),
        ]))])
    .card();
