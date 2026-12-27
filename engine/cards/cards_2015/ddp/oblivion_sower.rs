// Generated from the card store by `just card header`: notes go below the end marker.
//! Oblivion Sower {6}
//! Creature — Eldrazi, 5/8
//!
//! When you cast this spell, target opponent exiles the top four cards of their library, then you
//! may put any number of land cards that player owns from exile onto the battlefield under your
//! control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDS_THEY_OWN_IN_EXILE: Objects = Objects::All {
    zone: Zone::Exile,
    filter: Filter::All(&[land(), Filter::Owned(&target_player())]),
};

pub static CARD: CardDef = Printed::OblivionSower
    .abilities(&[Ability::triggered(&Trigger::CAST)
        .on_the_stack()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            exile(top_of_library(&target_player(), 4)),
            choose_any_number(
                you(),
                LANDS_THEY_OWN_IN_EXILE,
                Prompt::new(Purpose::Choose).places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield_under(those(), you())),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SOWER: &str = Card::OblivionSower;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Oblivion Sower exiles four and puts opponent's exiled lands onto battlefield",
        )
        .hand(P0, &[SOWER])
        .battlefield(P0, &[Card::Plains; 6])
        .exile(P0, &[Card::Mountain])
        .exile(P1, &[Card::Swamp])
        .library(
            P1,
            &[
                Card::Forest,
                Card::Island,
                Card::GrizzlyBears,
                Card::Plains,
                Card::Swamp,
            ],
        )
        .actions(&[
            ME.casts(SOWER),
            Resolve,
            ME.picks_up_to(Card::Swamp),
            ME.picks_up_to(Card::Forest),
            ME.picks_up_to(Card::Island),
            ME.picks_up_to(Card::Plains),
            ME.controls(Card::Swamp, 1),
            ME.controls(Card::Forest, 1),
            ME.controls(Card::Island, 1),
            ME.controls(Card::Plains, 7),
            ME.controls(Card::Mountain, 0),
            ME.has(Zone::Exile, Card::Mountain, 1),
            THEM.has(Zone::Exile, Card::GrizzlyBears, 1),
            Resolve,
            ME.controls(SOWER, 1),
        ]),
        Scenario::new("Oblivion Sower may leave all exiled lands in exile")
            .hand(P0, &[SOWER])
            .battlefield(P0, &[Card::Plains; 6])
            .library(
                P1,
                &[Card::Forest, Card::Island, Card::GrizzlyBears, Card::Plains],
            )
            .actions(&[
                ME.casts(SOWER),
                Resolve,
                ME.done_picking(),
                ME.controls(Card::Forest, 0),
                THEM.has(Zone::Exile, Card::Forest, 1),
                Resolve,
                ME.controls(SOWER, 1),
            ]),
    ];
}
