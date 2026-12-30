// Generated from the card store by `just card header`: notes go below the end marker.
//! The Horus Heresy {3}{U}{B}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — For each opponent, gain control of up to one target nonlegendary creature that player
//! controls for as long as this Saga remains on the battlefield.
//! II — Draw a card for each creature you control but don't own.
//! III — Starting with you, each player chooses a creature. Destroy each creature chosen this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each creature you control but don't own".
const CONTROLLED_NOT_OWNED: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Not(&Filter::Owned(&Players::You)),
]));

const ALL_CREATURES: Objects = permanents(Filter::Types(Types::CREATURE));

pub static CARD: CardDef = Printed::TheHorusHeresy
    .abilities(&[
        Ability::chapter(1)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
                    ]),
                )
                .for_each_opponent(),
            )
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::WhileSource(SourceBound::REMAINS),
            )),
        Ability::chapter(2).effect(&Effect::Draw {
            player: Players::You,
            count: Amount::Count(&CONTROLLED_NOT_OWNED),
        }),
        Ability::chapter(3).effect(&sequence(&[
            collect_each(
                Players::You,
                &ALL_CREATURES,
                Prompt::new(Purpose::Choose).places(Place::Graveyard, Place::None),
            ),
            destroy(those()),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HERESY: &str = Card::TheHorusHeresy;
    const MANA: &[&str] = &[
        Card::Island,
        Card::Swamp,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The Horus Heresy takes, draws and has each player choose")
            .interaction(&[Card::LlanowarElves])
            .seats(3)
            .hand(P0, &[HERESY])
            .battlefield(P0, MANA)
            .battlefield(P1, &[Card::LlanowarElves])
            .battlefield(P2, &[Prop::Flier])
            .library(P0, &[Card::Island; 8])
            .library(P1, &[Card::Island; 8])
            .library(P2, &[Card::Island; 8])
            .actions(&[
                ME.casts(HERESY),
                Resolve,
                ME.target_count(2),
                ME.targets(Card::LlanowarElves),
                Resolve,
                ME.controls(Card::LlanowarElves, 1),
                ME.controls(Prop::Flier, 1),
                advance_to(4, TurnStep::PrecombatMain),
                Resolve,
                // One card for the turn and one for each creature taken.
                ME.has_cards(Zone::Hand, 3),
                ME.passes(),
                ME.done_attacking(),
                advance_to(7, TurnStep::PrecombatMain),
                Resolve,
                ME.picks(Card::LlanowarElves),
                Player(P1).picks(Prop::Flier),
                Player(P2).picks(Card::LlanowarElves),
                Player(P1).has(Zone::Graveyard, Card::LlanowarElves, 1),
                Player(P2).has(Zone::Graveyard, Prop::Flier, 1),
            ]),
        Scenario::new("The Horus Heresy returns what it took as it leaves")
            .interaction(&[Card::Disenchant, Card::LlanowarElves])
            .hand(P0, &[HERESY, Card::Disenchant])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[Card::LlanowarElves])
            .actions(&[
                ME.casts(HERESY),
                Resolve,
                ME.target_count(1),
                Resolve,
                ME.controls(Card::LlanowarElves, 1),
                ME.casts(Card::Disenchant),
                Resolve,
                THEM.controls(Card::LlanowarElves, 1),
            ]),
        Scenario::new("The Horus Heresy asks you first on another player's turn")
            .interaction(&[Card::LlanowarElves, Card::SteadyProgress])
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P0, &[Card::SteadyProgress])
            .permanents(
                P0,
                &[
                    Permanent::new(HERESY).counters(CounterKind::Lore, 2),
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Island),
                ],
            )
            .battlefield(P1, &[Card::LlanowarElves, Prop::Flier])
            .library(P0, &[Card::Island; 3])
            .actions(&[
                ME.casts(Card::SteadyProgress),
                Resolve,
                ME.picks_up_to(HERESY),
                ME.picks(Card::LlanowarElves),
                THEM.picks(Prop::Flier),
                THEM.has(Zone::Graveyard, Card::LlanowarElves, 1),
                THEM.has(Zone::Graveyard, Prop::Flier, 1),
            ]),
    ];
}
