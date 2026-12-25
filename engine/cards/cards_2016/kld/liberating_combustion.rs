// Generated from the card store by `just card header`: notes go below the end marker.
//! Liberating Combustion {4}{R}
//! Sorcery
//!
//! Liberating Combustion deals 6 damage to target creature. You may search your library and/or
//! graveyard for a card named Chandra, Pyrogenius, reveal it, and put it into your hand. If you
//! search your library this way, shuffle.
// End of the generated card header.
// Provisional (unread dc2f3652b41f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LiberatingCombustion
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::Stop, vellum_card::Join::And])
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(6),
            },
            may(
                you(),
                &Effect::SearchZones {
                    searcher: Players::You,
                    owner: &Players::You,
                    zones: &[Zone::Library, Zone::Graveyard],
                    filter: Filter::Named("Chandra, Pyrogenius"),
                    count: Amount::Fixed(1),
                    found: Found::RevealToHand,
                    either: true,
                },
            ),
        ]))])
    .card();
