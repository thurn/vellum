// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistbind Clique {3}{U}
//! Creature — Faerie Wizard, 4/4
//!
//! Flash
//! Flying
//! Champion a Faerie (When this enters, sacrifice it unless you exile another Faerie you control.
//! When this leaves the battlefield, that card returns to the battlefield.)
//! When a Faerie is championed with this creature, tap all lands target player controls.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistbindClique
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::champion(&Effect::Keyword(&KeywordEffect::Champion {
            filter: &Filter::Subtype(Subtype::Faerie),
        })),
        Ability::champion_return(),
        Ability::triggered(&Trigger::championed_with_this(Filter::Subtype(
            Subtype::Faerie,
        )))
        .target(&TargetSpec::player())
        .effect(&Effect::Tap(permanents_controlled_by(
            &target_player(),
            Filter::Types(Types::LAND),
        ))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CLIQUE: &str = Card::MistbindClique;
    /// A creature of every type, so a Faerie.
    const FAERIE: &str = Card::WoodlandChangeling;
    const ISLANDS: [&str; 4] = [Card::Island; 4];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Mistbind Clique exiles a Faerie and taps the target player's lands")
            .interaction(&[FAERIE])
            .hand(P0, &[CLIQUE])
            .battlefield(
                P0,
                &[FAERIE, ISLANDS[0], ISLANDS[1], ISLANDS[2], ISLANDS[3]],
            )
            .battlefield(P1, &[Card::Forest, Card::Island])
            .library(P0, &[Card::Island])
            .library(P1, &[Card::Island])
            .actions(&[
                ME.casts(CLIQUE),
                Resolve,
                Resolve,
                ME.yes(),
                ME.targets_player(THEM),
                Resolve,
                ME.controls(CLIQUE, 1),
                ME.has(Zone::Exile, FAERIE, 1),
                THEM.tapped(Card::Forest, 1),
                THEM.tapped(Card::Island, 1),
            ]),
        Scenario::new("Mistbind Clique is sacrificed, tapping nothing, when no Faerie is exiled")
            .interaction(&[FAERIE])
            .hand(P0, &[CLIQUE])
            .battlefield(
                P0,
                &[FAERIE, ISLANDS[0], ISLANDS[1], ISLANDS[2], ISLANDS[3]],
            )
            .battlefield(P1, &[Card::Forest])
            .library(P0, &[Card::Island])
            .library(P1, &[Card::Island])
            .actions(&[
                ME.casts(CLIQUE),
                Resolve,
                Resolve,
                ME.no(),
                ME.has(Zone::Graveyard, CLIQUE, 1),
                ME.controls(FAERIE, 1),
                THEM.tapped(Card::Forest, 0),
            ]),
        Scenario::new("Mistbind Clique with no other Faerie is sacrificed and taps nothing")
            .hand(P0, &[CLIQUE])
            .battlefield(P0, &ISLANDS)
            .battlefield(P1, &[Card::Forest])
            .library(P0, &[Card::Island])
            .library(P1, &[Card::Island])
            .actions(&[
                ME.casts(CLIQUE),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, CLIQUE, 1),
                THEM.tapped(Card::Forest, 0),
            ]),
        Scenario::new("Mistbind Clique dying returns the Faerie it championed")
            .interaction(&[Card::GetLost, FAERIE])
            .hand(P0, &[CLIQUE, Card::GetLost])
            .battlefield(
                P0,
                &[
                    FAERIE,
                    ISLANDS[0],
                    ISLANDS[1],
                    ISLANDS[2],
                    ISLANDS[3],
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .library(P0, &[Card::Island])
            .library(P1, &[Card::Island])
            .actions(&[
                ME.casts(CLIQUE),
                Resolve,
                Resolve,
                ME.yes(),
                ME.targets_player(THEM),
                Resolve,
                ME.casts(Card::GetLost),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, CLIQUE, 1),
                ME.controls(FAERIE, 1),
            ]),
    ];
}
