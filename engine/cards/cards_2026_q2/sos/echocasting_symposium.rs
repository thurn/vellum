// Generated from the card store by `just card header`: notes go below the end marker.
//! Echocasting Symposium {4}{U}{U}
//! Sorcery — Lesson
//!
//! Target player creates a token that's a copy of target creature you control.
//! Paradigm (Then exile this spell. After you first resolve a spell with this name, you may cast a
//! copy of it from exile without paying its mana cost at the beginning of each of your first main
//! phases.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EchocastingSymposium
    .abilities(&[
        Ability::spell()
            .targeting(&[
                TargetSpec::player(),
                TargetSpec::permanent(creature_you_control()),
            ])
            .effect(&create_copy(target_player(), nth_target(1))),
        Ability::paradigm(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SYMPOSIUM: &str = Card::EchocastingSymposium;
    const CALM: &str = Card::BlossomingCalm;
    const ENTRY: Scenario = Scenario::setup()
        .hand(P0, &[SYMPOSIUM])
        .battlefield(
            P0,
            &[
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Prop::Vanilla,
                Prop::Flier,
            ],
        )
        .library(P0, &[Card::Island; 4])
        .library(P1, &[Card::Island; 4]);

    pub const SCENARIOS: &[Scenario] = &[
        ENTRY
            .titled("Echocasting Symposium has the targeted opponent create the copy")
            .actions(&[
                ME.casts(SYMPOSIUM),
                ME.targets_player(THEM),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.has(Zone::Battlefield, Prop::Vanilla, 1),
                ME.has(Zone::Battlefield, Prop::Vanilla, 1),
                ME.has(Zone::Exile, SYMPOSIUM, 1),
            ]),
        ENTRY
            .titled("Echocasting Symposium makes no token when its creature has left")
            .battlefield(P1, &[Card::Island; 3])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.casts(SYMPOSIUM),
                ME.targets_player(THEM),
                ME.targets(Prop::Vanilla),
                THEM.casts(Prop::Removal),
                THEM.targets(Prop::Vanilla),
                Resolve,
                THEM.has(Zone::Battlefield, Prop::Vanilla, 0),
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                ME.has(Zone::Exile, SYMPOSIUM, 1),
            ]),
        ENTRY
            .titled("Echocasting Symposium makes no token when its player gains hexproof")
            .interaction(&[CALM])
            .battlefield(P1, &[Card::Plains])
            .hand(P1, &[CALM])
            .actions(&[
                ME.casts(SYMPOSIUM),
                ME.targets_player(THEM),
                ME.targets(Prop::Vanilla),
                THEM.casts(CALM),
                Resolve,
                THEM.has(Zone::Battlefield, Prop::Vanilla, 0),
                ME.has(Zone::Battlefield, Prop::Vanilla, 1),
                ME.has(Zone::Exile, SYMPOSIUM, 1),
            ]),
        ENTRY
            .titled("Echocasting Symposium does not resolve once both targets are illegal")
            .interaction(&[CALM])
            .battlefield(
                P1,
                &[Card::Plains, Card::Island, Card::Island, Card::Island],
            )
            .hand(P1, &[CALM, Prop::Removal])
            .actions(&[
                ME.casts(SYMPOSIUM),
                ME.targets_player(THEM),
                ME.targets(Prop::Vanilla),
                THEM.casts(CALM),
                THEM.casts(Prop::Removal),
                THEM.targets(Prop::Vanilla),
                Resolve,
                Resolve,
                THEM.has(Zone::Battlefield, Prop::Vanilla, 0),
                ME.has(Zone::Graveyard, SYMPOSIUM, 1),
                ME.has(Zone::Exile, SYMPOSIUM, 0),
            ]),
    ];
}
