// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana's Indignation {X}{B}
//! Sorcery
//!
//! Mill X cards. Target player loses 2 life for each creature card put into your graveyard this
//! way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LilianasIndignation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            Effect::Mill {
                player: you(),
                count: Amount::X,
            },
            Effect::LoseLife {
                player: target_player(),
                amount: Amount::Times(
                    2,
                    &Amount::Count(&Objects::Matching(
                        &Objects::Those,
                        // With Rest in Peace out, the milled cards are exiled and count for nothing.
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::InZone(Zone::Graveyard),
                        ]),
                    )),
                ),
            },
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const INDIGNATION: &str = Card::LilianasIndignation;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Only the creature cards milled this way count")
            .battlefield(P0, &[Card::Swamp; 4])
            .hand(P0, &[INDIGNATION])
            .graveyard(P0, &[Prop::Flier])
            .library(
                P0,
                &[Prop::GreenCreature, Card::Forest, Prop::Flier, Card::Island],
            )
            .actions(&[
                ME.casts(INDIGNATION),
                ME.x(3),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(16),
                ME.life(20),
            ]),
        Scenario::new("Creature cards that Rest in Peace exiles count for nothing")
            .interaction(&[Card::RestInPeace])
            .battlefield(P0, &[Card::Swamp; 2])
            .battlefield(P1, &[Card::RestInPeace])
            .hand(P0, &[INDIGNATION])
            .library(P0, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(INDIGNATION),
                ME.x(1),
                ME.targets_player(THEM),
                Resolve,
                ME.has(Zone::Exile, Prop::GreenCreature, 1),
                THEM.life(20),
            ]),
    ];
}
