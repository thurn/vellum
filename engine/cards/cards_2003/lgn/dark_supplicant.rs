// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Supplicant {B}
//! Creature — Human Cleric, 1/1
//!
//! {T}, Sacrifice three Clerics: Search your graveyard, hand, and/or library for a card named Scion
//! of Darkness and put it onto the battlefield. If you search your library this way, shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkSupplicant
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice_n(Filter::Subtype(Subtype::Cleric), 3),
    ]))
    .effect(&Effect::SearchZones {
        searcher: you(),
        owner: &Players::You,
        zones: &[Zone::Graveyard, Zone::Hand, Zone::Library],
        filter: Filter::Named("Scion of Darkness"),
        count: Amount::Fixed(1),
        found: Found::OntoBattlefield,
        either: true,
    })])
    .card();
