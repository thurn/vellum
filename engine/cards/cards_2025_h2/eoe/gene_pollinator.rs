// Generated from the card store by `just card header`: notes go below the end marker.
//! Gene Pollinator {G}
//! Artifact Creature — Robot Insect, 1/2
//!
//! {T}, Tap an untapped permanent you control: Add one mana of any color.
// End of the generated card header.
// Provisional (no-oracle, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::GenePollinator
    .abilities(&[Ability::mana(
        Cost::of_parts(&[
            CostPart::TAP,
            CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::Whose(&Players::You),
                    other: false,
                    measure: Measure::Count(1),
                },
            ),
        ]),
        ManaSet::any_color(1),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // "An untapped permanent you control" need not be a land or a creature that has been
        // there since the turn began, but it can't be the Pollinator that {T} taps.
        Scenario::new("Gene Pollinator taps another creature to make green mana")
            .interaction(&[Card::LlanowarElves])
            .battlefield(P0, &[Card::GenePollinator, Prop::Vanilla])
            .hand(P0, &[Card::LlanowarElves])
            .actions(&[
                ME.casts(Card::LlanowarElves),
                ME.tapped(Card::GenePollinator, 1),
                ME.tapped(Prop::Vanilla, 1),
                Resolve,
                ME.controls(Card::LlanowarElves, 1),
            ]),
    ];
}
