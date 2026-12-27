// Generated from the card store by `just card header`: notes go below the end marker.
//! Vengevine {2}{G}{G}
//! Creature — Elemental, 4/3
//!
//! Haste
//! Whenever you cast a spell, if it's the second creature spell you cast this turn, you may return
//! this card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::CastNumber;

pub static CARD: CardDef = Printed::Vengevine
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::casts(Players::You, Filter::Types(Types::CREATURE))
                .numbered(CastNumber::ByCasterMatching(2))
        },
    )
    .in_graveyard()
    .effect(&may(you(), &return_to_battlefield(this())))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VENGEVINE: &str = Card::Vengevine;

    /// Vengevine is in P0's graveyard, and P0 has the mana for every spell below.
    const BURIED: Scenario = Scenario::setup().graveyard(P0, &[VENGEVINE]).battlefield(
        P0,
        &[
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Mountain,
        ],
    );

    pub const SCENARIOS: &[Scenario] = &[
        BURIED
            .titled("The second creature spell may return Vengevine and a third does not")
            .hand(P0, &[Prop::Vanilla, Prop::Vanilla, Prop::Vanilla])
            .actions(&[
                ME.casts(Prop::Vanilla),
                Resolve,
                ME.has(Zone::Graveyard, VENGEVINE, 1),
                ME.casts(Prop::Vanilla),
                Resolve,
                ME.no(),
                Resolve,
                ME.casts(Prop::Vanilla),
                Resolve,
                ME.has(Zone::Graveyard, VENGEVINE, 1),
            ]),
        BURIED
            .titled("A spell that is not a creature spell does not count for Vengevine")
            .interaction(&[Card::LightningBolt])
            .hand(P0, &[Prop::Vanilla, Card::LightningBolt, Prop::Vanilla])
            .actions(&[
                ME.casts(Prop::Vanilla),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                ME.has(Zone::Graveyard, VENGEVINE, 1),
                ME.casts(Prop::Vanilla),
                Resolve,
                ME.yes(),
                ME.controls(VENGEVINE, 1),
            ]),
        Scenario::new("A creature spell cast before Vengevine died counts")
            .interaction(&[Card::LightningBolt])
            .hand(P0, &[Prop::Vanilla, Card::LightningBolt, Prop::Vanilla])
            .battlefield(
                P0,
                &[
                    VENGEVINE,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Mountain,
                ],
            )
            .actions(&[
                ME.casts(Prop::Vanilla),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets(VENGEVINE),
                Resolve,
                ME.has(Zone::Graveyard, VENGEVINE, 1),
                ME.casts(Prop::Vanilla),
                Resolve,
                ME.yes(),
                ME.controls(VENGEVINE, 1),
            ]),
    ];
}
