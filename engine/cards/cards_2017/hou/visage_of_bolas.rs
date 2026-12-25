// Generated from the card store by `just card header`: notes go below the end marker.
//! Visage of Bolas {4}
//! Artifact
//!
//! When this artifact enters, you may search your library and/or graveyard for a card named Nicol
//! Bolas, the Deceiver, reveal it, and put it into your hand. If you search your library this way,
//! shuffle.
//! {T}: Add {U}, {B}, or {R}.
// End of the generated card header.
// Provisional (unread efca10a459b6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VisageOfBolas
    .abilities(&[
        when_enters(&may(
            you(),
            &Effect::SearchZones {
                searcher: Players::You,
                owner: &Players::You,
                zones: &[Zone::Library, Zone::Graveyard],
                filter: Filter::Named("Nicol Bolas, the Deceiver"),
                count: Amount::Fixed(1),
                found: Found::RevealToHand,
                either: true,
            },
        ))
        .joined(&[vellum_card::Join::And, vellum_card::Join::And]),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1110,
            amount: 1,
        }),
    ])
    .card();
