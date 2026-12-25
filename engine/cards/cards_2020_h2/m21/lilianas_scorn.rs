// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana's Scorn {3}{B}{B}
//! Sorcery
//!
//! Destroy target creature. You may search your library and/or graveyard for a card named Liliana,
//! Death Mage, reveal it, and put it into your hand. If you search your library this way, shuffle.
// End of the generated card header.
// Provisional (unread fd730fabf11b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LilianasScorn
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
                    filter: Filter::Named("Liliana, Death Mage"),
                    count: Amount::Fixed(1),
                    found: Found::RevealToHand,
                    either: true,
                },
            ),
        ]))])
    .card();
