//! Casting spells ([CR 601](https://yawgatog.com/resources/magic-rules/#R601)) and putting
//! abilities on the stack ([CR 603](https://yawgatog.com/resources/magic-rules/#R603)).

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Pick, Scenario};

use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

mod cast_limit;
mod colorless_as_color;
mod during_next_turn;
mod for_counters;
mod granted;
mod gravestorm;
mod harmonize;
mod next_spell_flash;
mod next_spell_storm;
mod next_turn;
mod omen;
mod permissions;
mod plays;
mod shared_modes;
mod sneak;
mod sneak_permits;
mod spell_grants;
mod storm;

pub use cast_limit::CAST_MANA_VALUE_LIMIT;
pub(crate) use colorless_as_color::BY_CARD as COLORLESS_AS_COLOR;
pub(crate) use during_next_turn::BY_CARD as DURING_NEXT_TURN;
pub(crate) use for_counters::BY_CARD as FOR_COUNTERS;
pub use for_counters::{FOR_ENERGY, FOR_MANA_VALUE};
pub use gravestorm::GRAVESTORM;
pub use harmonize::HARMONIZE;
pub(crate) use next_spell_flash::BY_CARD as NEXT_SPELL_FLASH;
pub(crate) use next_spell_storm::BY_CARD as NEXT_SPELL_STORM;
pub use next_turn::NEXT_TURN;
pub(crate) use permissions::BY_CARD as PERMISSIONS;
pub(crate) use plays::BY_CARD as PLAYS;
pub use sneak::SNEAK;
pub(crate) use sneak_permits::BY_CARD as SNEAK_PERMITS;
pub(crate) use spell_grants::BY_CARD as SPELL_GRANTS;
pub use storm::STORM;

/// Affinity counts artifacts before the player activates mana abilities (CR 601.2f and CR 601.2g).
pub const AFFINITY: &[Scenario] =
    &[
        Scenario::new("Thought Monitor keeps its discount when the Ironworks sacrifices itself")
            .interaction(&[names::KRARK_CLAN_IRONWORKS])
            .battlefield(
                P0,
                &[
                    names::KRARK_CLAN_IRONWORKS,
                    props::COLORLESS_CREATURE.card,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                ],
            )
            .hand(P0, &[names::THOUGHT_MONITOR])
            .actions(&[
                // Two artifacts reduce the cost to {4}{U}. The Ironworks and three Islands
                // pay it exactly.
                ME.casts(names::THOUGHT_MONITOR),
                ME.picks(names::KRARK_CLAN_IRONWORKS),
                ME.has(Zone::Graveyard, names::KRARK_CLAN_IRONWORKS, 1),
                ME.tapped(names::ISLAND, 3),
                Resolve,
                ME.controls(names::THOUGHT_MONITOR, 1),
            ]),
    ];

const MALCOLM: &str = names::MALCOLM_ALLURING_SCOUNDREL;

/// The creature attacks alone in `turn` and its trigger resolves.
const fn hit(turn: u16) -> [Action; 5] {
    [
        Action::AdvanceTo {
            turn,
            step: TurnStep::BeginningOfCombat,
        },
        Action::pass(P0),
        Action::choose(P0, DecisionKind::Attacker, MALCOLM),
        Action::AdvanceTo {
            turn,
            step: TurnStep::CombatDamage,
        },
        Action::Resolve,
    ]
}

const HITS: [[Action; 5]; 4] = [hit(1), hit(3), hit(5), hit(7)];

/// A card an effect lets a player cast is one they may cast
/// ([CR 608.2g](https://yawgatog.com/resources/magic-rules/#R6082g)): "If an effect
/// specifically instructs or allows a player to cast a spell during resolution, they do so
/// by following the steps in rules 601.2a-i". A land is no spell to cast
/// ([CR 305.9](https://yawgatog.com/resources/magic-rules/#R3059)), so with a land the card
/// discarded on the fourth hit nothing is offered and it stays in the graveyard.
pub const SCENARIOS: &[Scenario] =
    &[
        Scenario::new("An effect that lets a player cast a card offers no land")
            .permanents(P0, &[Permanent::new(MALCOLM)])
            .library(P0, &[names::ISLAND; 7])
            .library(P1, &[names::PLAINS, names::PLAINS, names::PLAINS])
            .actions(&[
                HITS[0][0],
                HITS[0][1],
                HITS[0][2],
                HITS[0][3],
                HITS[0][4],
                HITS[1][0],
                HITS[1][1],
                HITS[1][2],
                HITS[1][3],
                HITS[1][4],
                HITS[2][0],
                HITS[2][1],
                HITS[2][2],
                HITS[2][3],
                HITS[2][4],
                HITS[3][0],
                HITS[3][1],
                HITS[3][2],
                HITS[3][3],
                HITS[3][4],
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: MALCOLM,
                    kind: CounterKind::Chorus,
                    count: 4,
                }),
                Action::assert(Assertion::Stack { count: 0 }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::ISLAND),
                    count: 4,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some(names::ISLAND),
                    count: 3,
                }),
            ]),
    ];

const JACE: &str = names::JACE_VRYNS_PRODIGY;

const TELEPATH: &str = "Jace, Telepath Unbound";

/// A permission to cast a card "this turn" ends with the turn
/// ([CR 601.3](https://yawgatog.com/resources/magic-rules/#R6013)): "A player can begin to
/// cast a spell only if a rule or effect allows that player to cast it and no rule or effect
/// prohibits that player from casting it." On the player's next turn the sorcery in their
/// graveyard is no card they may cast.
pub const PERMITTED: &[Scenario] =
    &[
        Scenario::new("A card a player may cast this turn is not one they may cast the next")
            .permanents(
                P0,
                &[
                    Permanent::new(JACE).transformed(),
                    Permanent::new(names::PLAINS),
                ],
            )
            .graveyard(P0, &[names::OUST])
            .hand(P0, &[names::ISLAND])
            .permanents(P1, &[Permanent::new(JACE)])
            .library(P0, &[names::ISLAND, names::ISLAND])
            .library(P1, &[names::PLAINS, names::ISLAND])
            .actions(&[
                Action::activate(P0, TELEPATH, 1),
                Action::Resolve,
                // To pass, the land or the sorcery.
                Action::assert(Assertion::Decision {
                    player: P0,
                    kind: DecisionKind::Priority,
                    candidates: 3,
                }),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::pass(P1),
                Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PrecombatMain,
                },
                // To pass, the land or the planeswalker's first ability: no sorcery.
                Action::assert(Assertion::Decision {
                    player: P0,
                    kind: DecisionKind::Priority,
                    candidates: 3,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::OUST),
                    count: 1,
                }),
            ]),
    ];

const SAMBAR: &str = props::VANILLA.card;
const BLADE: &str = props::FLASH_CREATURE.card;

pub const SORCERY_TIMING: &[Scenario] = &[
    Scenario::new("A creature spell needs enough mana")
        .hand(P0, &[SAMBAR, names::ISLAND])
        .battlefield(P0, &[names::ISLAND])
        .actions(&[
            ME.deciding(DecisionKind::Priority, 2), // Pass or play the land.
            ME.plays(names::ISLAND),
            ME.casts(SAMBAR),
            ME.tapped(names::ISLAND, 2),
            Resolve,
            ME.controls(SAMBAR, 1),
        ]),
    Scenario::new("A creature without flash waits for the main phase and an empty stack")
        .at(1, P0, TurnStep::Upkeep)
        .hand(P0, &[SAMBAR, BLADE, names::PLAINS])
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .actions(&[
            ME.deciding(DecisionKind::Priority, 2), // Pass or cast the flash creature.
            advance_to(1, TurnStep::PrecombatMain),
            ME.deciding(DecisionKind::Priority, 4), // Pass, play the land or cast either spell.
            ME.casts(BLADE),
            stack(1),
            ME.deciding(DecisionKind::Priority, 1),
            Resolve,
            ME.casts(SAMBAR),
            Resolve,
            ME.controls(SAMBAR, 1),
            ME.controls(BLADE, 1),
        ]),
    Scenario::new("A creature spell uses the stack and enters under its caster's control")
        .hand(P0, &[SAMBAR, names::PLAINS])
        .battlefield(P0, &[names::ISLAND; 2])
        .actions(&[
            ME.casts(SAMBAR),
            stack(1),
            Action::assert(Assertion::StackObject {
                depth: 0,
                name: SAMBAR,
                spell: true,
                controller: P0,
            }),
            ME.tapped(names::ISLAND, 2),
            Action::assert(Assertion::ManaPool {
                player: P0,
                amounts: [0; 6],
            }),
            ME.deciding(DecisionKind::Priority, 1),
            Resolve,
            stack(0),
            ME.controls(SAMBAR, 1),
            ME.deciding(DecisionKind::Priority, 2),
        ]),
];

pub const LEGAL_TARGETS: &[Scenario] = &[
    Scenario::new("A removal spell waits until there is a legal target")
        .hand(P0, &[names::GET_LOST, names::ISLAND])
        .battlefield(P0, &[names::PLAINS; 2])
        .hand(P1, &[SAMBAR])
        .battlefield(P1, &[names::ISLAND; 2])
        .actions(&[
            ME.deciding(DecisionKind::Priority, 2), // Pass or play the land.
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(SAMBAR),
            Resolve,
            THEM.passes(),
            ME.casts(names::GET_LOST),
            THEM.has(Zone::Graveyard, SAMBAR, 1),
        ]),
    Scenario::new("A removal spell can choose either player's creature")
        .hand(P0, &[names::GET_LOST])
        .battlefield(P0, &[names::PLAINS, names::PLAINS, SAMBAR])
        .battlefield(P1, &[props::FLIER.card])
        .actions(&[
            ME.casts(names::GET_LOST),
            ME.deciding(DecisionKind::Target, 2),
            ME.targets(props::FLIER.card),
            Resolve,
            THEM.has(Zone::Graveyard, props::FLIER.card, 1),
            ME.controls(SAMBAR, 1),
        ]),
];

pub const KICKER_X: &[Scenario] =
    &[
        Scenario::new("Kicker X offers only the positive values its caster can pay")
            .interaction(&[names::MANA_CRYPT])
            .hand(P0, &[names::THIEVING_SKYDIVER])
            .battlefield(P0, &[names::ISLAND; 4])
            .battlefield(P1, &[names::MANA_CRYPT])
            .actions(&[
                ME.deciding(DecisionKind::Priority, 3), // Pass, cast normally or kick.
                Action::Cast {
                    player: P0,
                    card: names::THIEVING_SKYDIVER,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                ME.deciding(DecisionKind::X, 2),
                ME.x(2),
                ME.tapped(names::ISLAND, 4),
                Resolve,
                Resolve,
                ME.controls(names::THIEVING_SKYDIVER, 1),
                ME.controls(names::MANA_CRYPT, 1),
            ]),
    ];

pub const DUAL_KICKER: &[Scenario] = &[
    Scenario::new("A dual-kicker creature cast unkicked triggers neither kicker ability")
        .hand(P0, &[names::THORNSCAPE_BATTLEMAGE])
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::MOUNTAIN,
                names::PLAINS,
            ],
        )
        .battlefield(P1, &[props::ARTIFACT.card])
        .actions(&[
            ME.casts(names::THORNSCAPE_BATTLEMAGE),
            Resolve,
            stack(0),
            ME.controls(names::THORNSCAPE_BATTLEMAGE, 1),
            THEM.controls(props::ARTIFACT.card, 1),
            THEM.life(20),
        ]),
    Scenario::new("A dual-kicker creature kicked with its first kicker triggers only that ability")
        .hand(P0, &[names::THORNSCAPE_BATTLEMAGE])
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::MOUNTAIN,
                names::PLAINS,
            ],
        )
        .battlefield(P1, &[props::ARTIFACT.card])
        .actions(&[
            Action::Cast {
                player: P0,
                card: names::THORNSCAPE_BATTLEMAGE,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            ME.controls(names::THORNSCAPE_BATTLEMAGE, 1),
            THEM.controls(props::ARTIFACT.card, 1),
            THEM.life(18),
        ]),
    Scenario::new(
        "A dual-kicker creature kicked with its second kicker triggers only that ability",
    )
    .hand(P0, &[names::THORNSCAPE_BATTLEMAGE])
    .battlefield(
        P0,
        &[
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::MOUNTAIN,
            names::PLAINS,
        ],
    )
    .battlefield(P1, &[props::ARTIFACT.card])
    .actions(&[
        Action::Cast {
            player: P0,
            card: names::THORNSCAPE_BATTLEMAGE,
            face: FaceIx::FRONT,
            costs: Castings::only(1),
        },
        Resolve,
        Resolve,
        ME.controls(names::THORNSCAPE_BATTLEMAGE, 1),
        THEM.has(Zone::Graveyard, props::ARTIFACT.card, 1),
        THEM.life(20),
    ]),
    Scenario::new("A dual-kicker creature kicked with both kickers triggers both abilities")
        .hand(P0, &[names::THORNSCAPE_BATTLEMAGE])
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::MOUNTAIN,
                names::PLAINS,
            ],
        )
        .battlefield(P1, &[props::ARTIFACT.card])
        .actions(&[
            Action::Cast {
                player: P0,
                card: names::THORNSCAPE_BATTLEMAGE,
                face: FaceIx::FRONT,
                costs: Castings::only(0).with(1),
            },
            Resolve,
            Action::order_trigger(P0, names::THORNSCAPE_BATTLEMAGE, 1),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            ME.controls(names::THORNSCAPE_BATTLEMAGE, 1),
            THEM.has(Zone::Graveyard, props::ARTIFACT.card, 1),
            THEM.life(18),
        ]),
];

pub const OFFSPRING: &[Scenario] =
    &[
        Scenario::new("An unaffordable offspring cost is not offered")
            .hand(P0, &[names::THUNDERTRAP_TRAINER])
            .battlefield(P0, &[names::ISLAND; 2])
            .actions(&[
                ME.deciding(DecisionKind::Priority, 2),
                ME.casts(names::THUNDERTRAP_TRAINER),
                Resolve,
                Resolve,
                ME.controls(names::THUNDERTRAP_TRAINER, 1),
            ]),
    ];

pub const IMPENDING: &[Scenario] =
    &[
        Scenario::new("An impending spell is offered when its normal cost is unaffordable")
            .hand(P0, &[names::OVERLORD_OF_THE_MISTMOORS])
            .battlefield(P0, &[names::PLAINS; 4])
            .actions(&[
                ME.deciding(DecisionKind::Priority, 2),
                Action::Cast {
                    player: P0,
                    card: names::OVERLORD_OF_THE_MISTMOORS,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                Resolve,
                ME.counters(names::OVERLORD_OF_THE_MISTMOORS, CounterKind::Time, 4),
                ME.creature(names::OVERLORD_OF_THE_MISTMOORS, false),
                Resolve,
            ]),
    ];

/// A spell cast for its cleave cost has its text without the words in square brackets
/// ([CR 702.148a](https://yawgatog.com/resources/magic-rules/#R702148a)): Fierce
/// Retribution's "attacking" is gone, so it destroys a creature that never attacked.
pub const CLEAVE: &[Scenario] = &[Scenario::new("A cleaved spell loses its bracketed words")
    .hand(P0, &[names::FIERCE_RETRIBUTION])
    .battlefield(P0, &[names::PLAINS; 6])
    .battlefield(P1, &[props::VANILLA.card])
    .actions(&[
        Action::Cast {
            player: P0,
            card: names::FIERCE_RETRIBUTION,
            face: FaceIx::FRONT,
            costs: Castings::only(0),
        },
        Resolve,
        THEM.controls(props::VANILLA.card, 0),
    ])];

const TEFERI: &str = names::TEFERI_TIME_RAVELER;

pub const LOYALTY_TIMING: &[Scenario] =
    &[
        Scenario::new("Loyalty costs and timing limit the activations a planeswalker offers")
            .at(1, P0, TurnStep::Upkeep)
            .interaction(&[names::LIGHTNING_BOLT])
            .hand(P0, &[names::LIGHTNING_BOLT, names::ISLAND])
            .battlefield(P0, &[TEFERI, names::MOUNTAIN])
            .battlefield(P1, &[props::FLIER.card])
            .actions(&[
                ME.deciding(DecisionKind::Priority, 2), // Pass or cast Lightning Bolt.
                ME.casts(names::LIGHTNING_BOLT),
                ME.targets(TEFERI),
                Resolve,
                ME.has_loyalty(TEFERI, 1),
                advance_to(1, TurnStep::PrecombatMain),
                ME.deciding(DecisionKind::Priority, 3), // Pass, play the land or activate +1.
                ME.activates(TEFERI, 1),
                ME.has_loyalty(TEFERI, 2),
                Resolve,
                ME.deciding(DecisionKind::Priority, 2), // Pass or play the land.
            ]),
    ];

pub const SACRIFICED_SOURCE: &[Scenario] =
    &[
        Scenario::new("An activated ability resolves after its source was sacrificed")
            .battlefield(P0, &[names::STRIP_MINE])
            .battlefield(P1, &[names::ISLAND])
            .actions(&[
                ME.activates(names::STRIP_MINE, 1),
                ME.deciding(DecisionKind::Target, 2),
                ME.targets(names::ISLAND),
                ME.has(Zone::Graveyard, names::STRIP_MINE, 1),
                THEM.controls(names::ISLAND, 1),
                Resolve,
                THEM.has(Zone::Graveyard, names::ISLAND, 1),
            ]),
    ];

pub const TRIGGER_TARGETS: &[Scenario] = &[
    Scenario::new("A triggered ability chooses its target before it can resolve")
        .hand(P0, &[props::ARTIFACT.card])
        .battlefield(P0, &[names::PLAINS])
        .battlefield(P1, &[SAMBAR, props::EQUIPMENT.card])
        .actions(&[
            ME.casts(props::ARTIFACT.card),
            Resolve,
            ME.deciding(DecisionKind::Target, 2),
            ME.targets(SAMBAR),
            stack(1),
            Resolve,
            THEM.has(Zone::Exile, SAMBAR, 1),
            THEM.controls(props::EQUIPMENT.card, 1),
        ]),
    Scenario::new("A triggered ability with no legal target leaves the stack")
        .hand(P0, &[props::ARTIFACT.card])
        .battlefield(P0, &[names::PLAINS, SAMBAR])
        .actions(&[
            ME.casts(props::ARTIFACT.card),
            Resolve,
            stack(0),
            ME.controls(props::ARTIFACT.card, 1),
            ME.controls(SAMBAR, 1),
        ]),
];

pub const CONDITIONAL_MODES: &[Scenario] = &[
    Scenario::new("A conditional modal spell chooses both modes when its condition holds")
        .interaction(&[names::HARDENED_SCALES])
        .hand(P0, &[names::SOUL_TRANSFER])
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                props::ARTIFACT.card,
                names::HARDENED_SCALES,
            ],
        )
        .graveyard(P0, &[SAMBAR])
        .battlefield(P1, &[props::FLIER.card])
        .actions(&[
            ME.casts(names::SOUL_TRANSFER),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            Resolve,
            THEM.has(Zone::Exile, props::FLIER.card, 1),
            ME.has(Zone::Hand, SAMBAR, 1),
        ]),
    Scenario::new("A conditional optional modal spell can stop after one mode")
        .interaction(&[names::HARDENED_SCALES])
        .hand(P0, &[names::SOUL_TRANSFER])
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                props::ARTIFACT.card,
                names::HARDENED_SCALES,
            ],
        )
        .graveyard(P0, &[SAMBAR])
        .battlefield(P1, &[props::FLIER.card])
        .actions(&[
            ME.casts(names::SOUL_TRANSFER),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            ME.answers(DecisionKind::Mode, Pick::Pass),
            Resolve,
            THEM.has(Zone::Exile, props::FLIER.card, 1),
            ME.has(Zone::Graveyard, SAMBAR, 1),
        ]),
    Scenario::new("A conditional modal spell chooses one mode when its condition is false")
        .hand(P0, &[names::SOUL_TRANSFER])
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                props::ARTIFACT.card,
            ],
        )
        .graveyard(P0, &[SAMBAR])
        .battlefield(P1, &[props::FLIER.card])
        .actions(&[
            ME.casts(names::SOUL_TRANSFER),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            Resolve,
            THEM.has(Zone::Exile, props::FLIER.card, 1),
            ME.has(Zone::Graveyard, SAMBAR, 1),
        ]),
];

/// Mana spent to cast a spell is tracked on the stack and carried into entering replacements
/// ([CR 614.12](https://yawgatog.com/resources/magic-rules/#R61412)): Mockingbird cast with
/// X = 1 spends 2 mana ({1}{U}) and may enter as a copy of a mana-value-2 creature, while
/// Mockingbird cast with X = 0 spends 1 mana ({U}) and cannot.
pub const MANA_SPENT: &[Scenario] = &[
    Scenario::new("Mockingbird cast for one mana can copy Elite Vanguard")
        .interaction(&[names::ELITE_VANGUARD])
        .hand(P0, &[names::MOCKINGBIRD])
        .battlefield(P0, &[names::ISLAND])
        .battlefield(P1, &[names::ELITE_VANGUARD, props::VANILLA.card])
        .actions(&[
            ME.casts(names::MOCKINGBIRD),
            Resolve,
            ME.picks_up_to(names::ELITE_VANGUARD),
            ME.controls(names::ELITE_VANGUARD, 1),
        ]),
    Scenario::new("Mockingbird cast for 2 mana enters as a copy of a mana-value-2 creature")
        .hand(P0, &[names::MOCKINGBIRD])
        .battlefield(P0, &[names::ISLAND, names::ISLAND])
        .battlefield(P1, &[props::VANILLA.card])
        .actions(&[
            ME.casts(names::MOCKINGBIRD),
            ME.answers(DecisionKind::X, Pick::Number { n: 1 }),
            Resolve,
            ME.picks_up_to(props::VANILLA.card),
            ME.controls(props::VANILLA.card, 1),
        ]),
    Scenario::new("Mockingbird cast for 1 mana cannot copy a mana-value-2 creature")
        .hand(P0, &[names::MOCKINGBIRD])
        .battlefield(P0, &[names::ISLAND])
        .battlefield(P1, &[props::VANILLA.card])
        .actions(&[
            ME.casts(names::MOCKINGBIRD),
            Resolve,
            ME.controls(names::MOCKINGBIRD, 1),
        ]),
];

pub const CONDITIONAL_ALTERNATIVE: &[Scenario] = &[
    Scenario::new("A Swamp permits paying life instead of mana")
        .hand(P0, &[names::SNUFF_OUT])
        .permanents(P0, &[Permanent::new(names::SWAMP).tapped()])
        .battlefield(P1, &[props::FLIER.card, props::VANILLA.card])
        .actions(&[
            Action::Cast {
                player: P0,
                card: names::SNUFF_OUT,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.targets(props::FLIER.card),
            Resolve,
            ME.life(16),
            THEM.has(Zone::Graveyard, props::FLIER.card, 1),
        ]),
    Scenario::new("Without a Swamp the life cost is unavailable")
        .hand(P0, &[names::SNUFF_OUT, names::PLAINS])
        .battlefield(P0, &[names::PLAINS])
        .battlefield(P1, &[props::FLIER.card])
        .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
];

pub const FIRST_SPELL: &[Scenario] =
    &[
        Scenario::new("The first spell can be cast free before the caster's first turn")
            .at(1, P0, TurnStep::Upkeep)
            .hand(P1, &[names::ONCE_UPON_A_TIME])
            .library(
                P1,
                &[
                    names::ISLAND,
                    props::ARTIFACT.card,
                    props::ARTIFACT.card,
                    props::SORCERY.card,
                    names::SWAMP,
                    names::FOREST,
                ],
            )
            .actions(&[
                Action::Cast {
                    player: P1,
                    card: names::ONCE_UPON_A_TIME,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                Resolve,
                THEM.yes(),
                THEM.deciding(DecisionKind::ChooseObject, 2),
                THEM.picks(names::SWAMP),
                THEM.has(Zone::Hand, names::SWAMP, 1),
                THEM.has(Zone::Graveyard, names::ONCE_UPON_A_TIME, 1),
            ]),
    ];

pub const REPLICATE: &[Scenario] =
    &[
        Scenario::new("Replicate pays the replicate cost and retargets its copy")
            .interaction(&[names::MANA_CRYPT])
            .hand(P0, &[names::SHATTERING_SPREE])
            .battlefield(P0, &[names::MOUNTAIN; 2])
            .battlefield(P1, &[props::ARTIFACT.card, names::MANA_CRYPT])
            .actions(&[
                ME.casts(names::SHATTERING_SPREE),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                ME.targets(props::ARTIFACT.card),
                ME.tapped(names::MOUNTAIN, 2),
                Resolve,
                ME.targets(names::MANA_CRYPT),
                Resolve,
                Resolve,
                THEM.has(Zone::Graveyard, props::ARTIFACT.card, 1),
                THEM.has(Zone::Graveyard, names::MANA_CRYPT, 1),
            ]),
    ];

/// Under [CR 702.183a], "As an additional cost to cast this spell, pay the cost associated
/// with that mode." Thundara needs four mana total and deals enough damage to kill a 3/3.
///
/// [CR 702.183a]: https://yawgatog.com/resources/magic-rules/#R702183a
pub const TIERED: &[Scenario] =
    &[
        Scenario::new("The chosen tier adds its mana to the cost of the spell")
            .hand(P0, &[names::THUNDER_MAGIC])
            .battlefield(P0, &[names::MOUNTAIN; 4])
            .battlefield(P1, &[props::GREEN_WHITE_CREATURE.card])
            .actions(&[
                ME.casts(names::THUNDER_MAGIC),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                Resolve,
                ME.tapped(names::MOUNTAIN, 4),
                THEM.has(Zone::Graveyard, props::GREEN_WHITE_CREATURE.card, 1),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::MALCOLM_ALLURING_SCOUNDREL, SCENARIOS),
    (names::JACE_VRYNS_PRODIGY, PERMITTED),
    (props::VANILLA.card, SORCERY_TIMING),
    (names::TEFERI_TIME_RAVELER, LOYALTY_TIMING),
    (names::GET_LOST, LEGAL_TARGETS),
    (names::THIEVING_SKYDIVER, KICKER_X),
    (names::THORNSCAPE_BATTLEMAGE, DUAL_KICKER),
    (names::THUNDERTRAP_TRAINER, OFFSPRING),
    (names::OVERLORD_OF_THE_MISTMOORS, IMPENDING),
    (names::THOUGHT_MONITOR, AFFINITY),
    (names::STRIP_MINE, SACRIFICED_SOURCE),
    (props::ARTIFACT.card, TRIGGER_TARGETS),
    (names::TENDRILS_OF_AGONY, STORM),
    (names::BITTER_ORDEAL, GRAVESTORM),
    (names::SOUL_TRANSFER, CONDITIONAL_MODES),
    (names::THUNDER_MAGIC, TIERED),
    (names::VINCENTS_LIMIT_BREAK, shared_modes::SHARED),
    (names::MOCKINGBIRD, MANA_SPENT),
    (names::LAVINIA_AZORIUS_RENEGADE, CAST_MANA_VALUE_LIMIT),
    (names::ONCE_UPON_A_TIME, FIRST_SPELL),
    (names::SNUFF_OUT, CONDITIONAL_ALTERNATIVE),
    (names::DONATELLOS_TECHNIQUE, SNEAK),
    (names::ALANIAS_PATHMAKER, NEXT_TURN),
    (names::SHATTERING_SPREE, REPLICATE),
    (names::FIERCE_RETRIBUTION, CLEAVE),
    (names::MAMMOTH_BELLOW, HARMONIZE),
    (names::DIRGUR_ISLAND_DRAGON, omen::SCENARIOS),
    (names::TEVAL_ARBITER_OF_VIRTUE, granted::DELVE),
    (names::SONGCRAFTER_MAGE, granted::HARMONIZE),
    (names::TAIGAM_MASTER_OPPORTUNIST, granted::SUSPEND),
    (names::MISTRISE_VILLAGE, granted::PROTECTED),
    (names::KOTIS_THE_FANGKEEPER, granted::ANY_NUMBER),
];
