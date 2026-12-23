// Generated from the card store by `just card header`: notes go below the end marker.
//! Heap Gate
//! Land — Gate
//!
//! {T}: Add {C}.
//! {1}, {T}: Add one mana of any color.
//! {1}, {T}, Tap an untapped Gate you control: Create a Treasure token. (It's an artifact with
//! "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.

use crate::prelude::*;
use crate::tokens::TREASURE;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::HeapGate
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::any_color(1),
        ),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[
                CostPart::TAP,
                CostPart::Chosen(
                    CostAction::Tap,
                    Chosen {
                        zone: Zone::Battlefield,
                        filter: Filter::All(&[
                            Filter::Not(&Filter::Tapped),
                            Filter::Subtype(Subtype::Gate),
                            Filter::Whose(&Players::You),
                        ]),
                        other: false,
                        measure: Measure::Count(1),
                    },
                ),
            ],
        ))
        .effect(&create_tokens(you(), &TREASURE, 1)),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::TREASURE_TOKEN;

    pub const SCENARIOS: &[Scenario] = &[
        // CR 118.3: Heap Gate is a Gate, but its own {T} taps it, so it can't also be the
        // untapped Gate the cost taps. Alone, it can't make a Treasure.
        Scenario::new("Heap Gate alone can't tap itself twice for a Treasure")
            .battlefield(P0, &[Card::HeapGate, Card::Wastes])
            // A land to play, so that the player stops at priority.
            .hand(P0, &[Card::Island])
            .actions(&[ME.can_activate(Card::HeapGate, false)]),
        // CR 601.2g: the other Gate is the only mana for the {1}, and a Gate tapped for mana
        // is no untapped Gate to tap.
        Scenario::new("Heap Gate's one other Gate can't both pay and be tapped")
            .battlefield(P0, &[Card::HeapGate, Card::HeapGate])
            .hand(P0, &[Card::Island])
            .actions(&[ME.can_activate(Card::HeapGate, false)]),
        Scenario::new("Heap Gate's Treasure provides exactly one mana")
            .battlefield(P0, &[Card::HeapGate, Card::HeapGate, Card::Wastes])
            .hand(P0, &[Prop::Artifact])
            .actions(&[
                ME.activates(Card::HeapGate, 2),
                Resolve,
                ME.controls(TREASURE_TOKEN, 1),
                ME.casts(Prop::Artifact),
                ME.controls(TREASURE_TOKEN, 0),
                ME.mana(ManaColor::White, 0),
                Resolve,
                ME.controls(Prop::Artifact, 1),
            ]),
    ];
}
