// Generated from the card store by `just card header`: notes go below the end marker.
//! Arachnus Spinner {5}{G}
//! Creature — Spider, 5/7
//!
//! Reach
//! Tap an untapped Spider you control: Search your graveyard and/or library for a card named
//! Arachnus Web and put it onto the battlefield attached to target creature. If you search your
//! library this way, shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::ArachnusSpinner
    .keywords(Keywords::REACH)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Subtype(Subtype::Spider),
                Filter::Whose(&Players::You),
            ]),
            other: false,
            measure: Measure::Count(1),
        },
    )]))
    .target(&TargetSpec::creature())
    .effect(&Effect::SearchZones {
        searcher: you(),
        owner: &Players::You,
        zones: &[Zone::Library, Zone::Graveyard],
        filter: Filter::Named(Card::ArachnusWeb),
        count: Amount::Fixed(1),
        found: Found::OntoBattlefieldAttachedToTarget,
        either: true,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPINNER: &str = Card::ArachnusSpinner;
    const WEB: &str = Card::ArachnusWeb;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Arachnus Spinner finds the Web in its graveyard")
            .interaction(&[WEB])
            .battlefield(P0, &[SPINNER])
            .graveyard(P0, &[WEB])
            .battlefield(P1, &[Card::HillGiant])
            .actions(&[
                ME.activates(SPINNER, 0),
                ME.targets(Card::HillGiant),
                Resolve,
                ME.chooses_number(1),
                ME.picks_up_to(WEB),
                ME.controls(WEB, 1),
                ME.tapped(SPINNER, 1),
            ]),
        Scenario::new("Arachnus Spinner finds the Web in its library")
            .interaction(&[WEB])
            .battlefield(P0, &[SPINNER])
            .library(P0, &[WEB])
            .battlefield(P1, &[Card::HillGiant])
            .actions(&[
                ME.activates(SPINNER, 0),
                ME.targets(Card::HillGiant),
                Resolve,
                ME.chooses_number(0),
                ME.picks_up_to(WEB),
                ME.controls(WEB, 1),
            ]),
    ];
}
