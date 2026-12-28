// Generated from the card store by `just card header`: notes go below the end marker.
//! Q, Your Illustrious Host {W}{U}{B}{R}{G}
//! Legendary Creature — Q, 5/5
//!
//! Tap three untapped Faeries you control: Exile cards from the top of your library until you exile
//! a nonland card. You may cast that card without paying its mana cost.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::QYourIllustriousHost
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Subtype(Subtype::Faerie),
                Filter::Whose(&Players::You),
            ]),
            other: false,
            measure: Measure::Count(3),
        },
    )]))
    .effect(&Effect::ExileUntil {
        player: you(),
        matching: ExileMatch::Card {
            filter: Filter::Not(&Filter::Types(Types::LAND)),
            below: None,
        },
        when_found: &may_cast_free(you(), those()),
    })])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Card)),
        (1, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Lands are passed over and the first nonland card is cast free.
        Scenario::new("casts the first nonland card")
            .interaction(&[Card::FaerieSeer])
            .battlefield(
                P0,
                &[
                    Card::QYourIllustriousHost,
                    Card::FaerieSeer,
                    Card::FaerieSeer,
                    Card::FaerieSeer,
                ],
            )
            .library(P0, &[Card::Island, Card::GrizzlyBears])
            .actions(&[
                ME.activates(Card::QYourIllustriousHost, 0),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Card::GrizzlyBears),
                Resolve,
                ME.controls(Card::GrizzlyBears, 1),
                ME.has(Zone::Exile, Card::Island, 1),
            ]),
    ];
}
