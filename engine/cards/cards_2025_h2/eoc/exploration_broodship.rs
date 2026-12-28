// Generated from the card store by `just card header`: notes go below the end marker.
//! Exploration Broodship {G}
//! Artifact — Spacecraft, 4/4
//!
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 8+.)
//! 3+ | You may play an additional land on each of your turns.
//! 8+ | Flying
//! Once during each of your turns, you may cast a permanent spell from your graveyard by
//! sacrificing a land in addition to paying its other costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExplorationBroodship
    .abilities(&[
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<3>(&[Modification::grant(0)])),
        Ability::static_ability(&LayerSpec::stationed::<8>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
            Modification::AddKeywords(Keywords::FLYING),
            Modification::grant(1),
        ])),
    ])
    .grants(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ExtraLandPlays(1),
            when: When::AsUsual,
        }),
        Ability::cast_from_graveyard_each_turn_paying(&EachTurnCast {
            spells: Filter::Types(Types::PERMANENT),
            parts: &[CostPart::sacrifice(Filter::Types(Types::LAND))],
            exiled_instead: false,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHIP: &str = Card::ExplorationBroodship;
    const FOREST: &str = Card::Forest;
    /// A creature spell for {0}, which is there to cast from the hand too, and a sorcery, which is no
    /// permanent spell.
    const CREATURE: &str = Prop::ColorlessCreature;
    const SORCERY: &str = Prop::Sorcery;

    const fn charged(count: u8) -> Permanent {
        Permanent::new(SHIP).counters(CounterKind::Charge, count)
    }

    const BASE: Scenario = Scenario::setup()
        .library(P0, &[Card::Island; 4])
        .library(P1, &[Card::Island; 4]);

    /// Casts it from the graveyard for what the ship asks beside its other costs.
    const CAST: Action = Action::Cast {
        player: P0,
        card: CREATURE,
        face: FaceIx::FRONT,
        costs: Castings::NONE.with_added_way(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("at eight counters a permanent spell is cast by sacrificing a land")
            .permanents(P0, &[const { charged(8) }])
            .battlefield(P0, &[FOREST])
            .graveyard(P0, &[CREATURE, CREATURE, SORCERY])
            .actions(&[
                CAST,
                Resolve,
                ME.controls(CREATURE, 1),
                ME.controls(FOREST, 0),
                ME.has(Zone::Graveyard, FOREST, 1),
                ME.has(Zone::Graveyard, SORCERY, 1),
            ]),
        BASE.titled("the permission is for one spell a turn")
            .permanents(P0, &[const { charged(8) }])
            .battlefield(P0, &[FOREST, FOREST, FOREST])
            .graveyard(P0, &[CREATURE, CREATURE])
            .actions(&[
                CAST,
                Resolve,
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: CREATURE,
                    available: false,
                }),
            ]),
        BASE.titled("with no land to sacrifice nothing is cast from the graveyard")
            .permanents(P0, &[const { charged(8) }])
            .hand(P0, &[CREATURE])
            .graveyard(P0, &[CREATURE])
            .actions(&[Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Graveyard,
                card: CREATURE,
                available: false,
            })]),
        BASE.titled("at seven counters only the additional land may be played")
            .permanents(P0, &[const { charged(7) }])
            .battlefield(P0, &[FOREST])
            .graveyard(P0, &[CREATURE])
            .hand(P0, &[FOREST, FOREST, CREATURE])
            .actions(&[
                ME.plays(FOREST),
                ME.plays(FOREST),
                ME.controls(FOREST, 3),
                ME.creature(SHIP, false),
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: CREATURE,
                    available: false,
                }),
            ]),
    ];
}
