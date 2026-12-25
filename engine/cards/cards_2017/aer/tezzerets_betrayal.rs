// Generated from the card store by `just card header`: notes go below the end marker.
//! Tezzeret's Betrayal {3}{U}{B}
//! Sorcery
//!
//! Destroy target creature. You may search your library and/or graveyard for a card named Tezzeret,
//! Master of Metal, reveal it, and put it into your hand. If you search your library this way,
//! shuffle.
// End of the generated card header.
// Provisional (unread 687a3b2827ea, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TezzeretsBetrayal
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::Stop, vellum_card::Join::And])
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy(target()),
            may(
                you(),
                &Effect::SearchZones {
                    searcher: Players::You,
                    owner: &Players::You,
                    zones: &[Zone::Library, Zone::Graveyard],
                    filter: Filter::Named("Tezzeret, Master of Metal"),
                    count: Amount::Fixed(1),
                    found: Found::RevealToHand,
                    either: true,
                },
            ),
        ]))])
    .card();
