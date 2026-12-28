// Generated from the card store by `just card header`: notes go below the end marker.
//! Supreme Inquisitor {3}{U}{U}
//! Creature — Human Wizard, 1/3
//!
//! Tap five untapped Wizards you control: Search target player's library for up to five cards and
//! exile them. Then that player shuffles.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

/// "Up to five cards" of any kind: a filter that names no quality lets the searcher stop early.
const ANY_CARD: Filter = Filter::All(&[]);

pub static CARD: CardDef = Printed::SupremeInquisitor
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Subtype(Subtype::Wizard),
                Filter::Whose(&Players::You),
            ]),
            other: false,
            measure: Measure::Count(5),
        },
    )]))
    .target(&TargetSpec::player())
    .effect(&Effect::SearchZones {
        searcher: Players::You,
        owner: &target_player(),
        zones: &[Zone::Library],
        filter: ANY_CARD,
        count: Amount::Fixed(5),
        found: Found::Exile,
        either: false,
    })])
    .wordings(&[Wording::of(0).joined(&[Join::And, Join::StopThen])])
    .card();
