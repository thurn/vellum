// Generated from the card store by `just card header`: notes go below the end marker.
//! Zefram Cochrane, Warp Pioneer {2}{U}
//! Legendary Creature — Human Pilot, 2/3
//!
//! You may look at the top card of your library any time.
//! Once during each of your turns, you may cast an artifact spell from the top of your library.
//! Spacecraft you control enter with two additional charge counters on them.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZeframCochraneWarpPioneer
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTopOnceEachTurn {
                spells: Filter::Types(Types::ARTIFACT),
            },
            when: When::AsUsual,
        })
        .only_if(&Condition::TurnOf(Players::You)),
        Ability::replacing(&Replacement::others_enter_with_counters(
            &Filter::All(&[
                Filter::Subtype(Subtype::Spacecraft),
                Filter::Whose(&Players::You),
            ]),
            CounterKind::Charge,
            &Amount::Fixed(2),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Zefram Cochrane casts one artifact from the top of the library")
                .battlefield(
                    P0,
                    &[
                        Card::ZeframCochraneWarpPioneer,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .library(P0, &[Prop::Artifact, Card::Island])
                .actions(&[
                    ME.casts(Prop::Artifact),
                    Resolve,
                    ME.controls(Prop::Artifact, 1),
                ]),
        ];
}
