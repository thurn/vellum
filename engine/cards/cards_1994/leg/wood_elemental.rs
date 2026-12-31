// Generated from the card store by `just card header`: notes go below the end marker.
//! Wood Elemental {3}{G}
//! Creature — Elemental, */*
//!
//! As this creature enters, sacrifice any number of untapped Forests.
//! Wood Elemental's power and toughness are each equal to the number of Forests sacrificed as it
//! entered.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const UNTAPPED_FORESTS: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Forest),
    Filter::Not(&Filter::Tapped),
]);

/// The sacrifice as it enters, which gives it no counters.
static SACRIFICES: Replacement = Replacement::devour(0, &UNTAPPED_FORESTS);

const FORESTS_SACRIFICED: Amount = Amount::Devoured(Objects::This);

pub static CARD: CardDef = Printed::WoodElemental
    .abilities(&[
        Ability::devour_filtered(&SACRIFICES),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&FORESTS_SACRIFICED, &FORESTS_SACRIFICED)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ELEMENTAL: &str = Card::WoodElemental;
    const FOREST: &str = Card::Forest;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("it is as large as the number of untapped Forests sacrificed")
            .battlefield(P0, &[FOREST; 7])
            .hand(P0, &[ELEMENTAL])
            .actions(&[
                ME.casts(ELEMENTAL),
                Resolve,
                ME.picks_up_to(FOREST),
                ME.picks_up_to(FOREST),
                ME.done_picking(),
                ME.controls(FOREST, 5),
                ME.pt(ELEMENTAL, 2, 2),
                ME.counters(ELEMENTAL, CounterKind::PlusOne, 0),
            ]),
        Scenario::new("with no untapped Forest it is 0/0 and dies")
            .battlefield(P0, &[FOREST; 4])
            .battlefield(P1, &[FOREST; 2])
            .hand(P0, &[ELEMENTAL])
            .actions(&[
                ME.casts(ELEMENTAL),
                Resolve,
                ME.has(Zone::Graveyard, ELEMENTAL, 1),
                ME.controls(FOREST, 4),
                THEM.controls(FOREST, 2),
            ]),
        Scenario::new("returned by Zombify it asks for Forests too")
            .interaction(&[Card::Zombify])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    FOREST,
                    FOREST,
                ],
            )
            .hand(P0, &[Card::Zombify])
            .graveyard(P0, &[ELEMENTAL])
            .actions(&[
                ME.casts(Card::Zombify),
                Resolve,
                ME.picks_up_to(FOREST),
                ME.done_picking(),
                ME.controls(FOREST, 1),
                ME.pt(ELEMENTAL, 1, 1),
            ]),
    ];
}
