//! A replaced loss and a win that checks the battlefield after creating a token.

use vellum_card::{Colors, CounterKind};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, GameFormat, P0, P1, P2, Scenario};
use vellum_scenario_types::{Counters, ME, Player, Resolve, THEM, advance_to, wins};

use crate::names;

const ANGEL: &str = names::EXQUISITE_ARCHANGEL;
const BOLT: &str = names::LIGHTNING_BOLT;
const AURA: &str = names::MECHANIZED_PRODUCTION;
const RING: &str = names::SOL_RING;
const FLIER: &str = names::ORNITHOPTER;
const LAND: &str = names::ISLAND;

const LOSS: &[Scenario] = &[
    Scenario::new("a concession bypasses loss replacements")
        .battlefield(P0, &[ANGEL])
        .actions(&[Action::Concede { player: P0 }, wins(THEM)]),
    Scenario::new("a player who cannot lose keeps the replacement source")
        .interaction(&[names::PLATINUM_ANGEL, BOLT])
        .life(P1, 2)
        .battlefield(P0, &[names::MOUNTAIN])
        .battlefield(P1, &[ANGEL, names::PLATINUM_ANGEL])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(-1),
            THEM.controls(ANGEL, 1),
        ]),
    Scenario::new("one replacement covers both a failed draw and zero life")
        .interaction(&[names::SIGN_IN_BLOOD])
        .life(P1, 2)
        .library(P1, &[LAND])
        .battlefield(P0, &[names::SWAMP; 2])
        .battlefield(P1, &[ANGEL, ANGEL])
        .hand(P0, &[names::SIGN_IN_BLOOD])
        .actions(&[
            ME.casts(names::SIGN_IN_BLOOD),
            ME.targets_player(THEM),
            Resolve,
            THEM.picks(ANGEL),
            advance_to(1, TurnStep::End),
            THEM.life(20),
            THEM.controls(ANGEL, 1),
        ]),
    Scenario::new("the tenth poison counter still causes a loss on the next check")
        .interaction(&[names::PROLOGUE_TO_PHYRESIS])
        .player_counters(
            P1,
            &[Counters {
                kind: CounterKind::Poison,
                count: 9,
            }],
        )
        .battlefield(P0, &[LAND; 2])
        .battlefield(P1, &[ANGEL, ANGEL])
        .hand(P0, &[names::PROLOGUE_TO_PHYRESIS])
        .actions(&[
            ME.casts(names::PROLOGUE_TO_PHYRESIS),
            Resolve,
            THEM.picks(ANGEL),
            wins(ME),
        ]),
    Scenario::new(
        "a returning permanent asks for a color when one opponent leaves and another survives",
    )
    .seats(3)
    .format(GameFormat::Commander)
    .at(1, P0, TurnStep::PrecombatMain)
    .command_zone(P0, &[names::ISAMARU_HOUND_OF_KONDA])
    .command_zone(P1, &[names::ISAMARU_HOUND_OF_KONDA])
    .command_zone(P2, &[names::ISAMARU_HOUND_OF_KONDA])
    .life(P1, 3)
    .life(P2, 3)
    .interaction(&[
        names::FLAME_RIFT,
        names::BANISHING_LIGHT,
        names::COLDSTEEL_HEART,
    ])
    .battlefield(P0, &[names::MOUNTAIN; 2])
    .battlefield(P1, &[ANGEL])
    .battlefield(P2, &[names::PLAINS; 3])
    .hand(P0, &[names::COLDSTEEL_HEART, names::FLAME_RIFT])
    .hand(P2, &[names::BANISHING_LIGHT])
    .actions(&[
        ME.casts(names::COLDSTEEL_HEART),
        Resolve,
        ME.chooses_color(Colors::RED),
        advance_to(2, TurnStep::BeginningOfCombat),
        THEM.passes(),
        THEM.done_attacking(),
        advance_to(3, TurnStep::PrecombatMain),
        Player(P2).casts(names::BANISHING_LIGHT),
        Resolve,
        Player(P2).targets(names::COLDSTEEL_HEART),
        Resolve,
        ME.has(Zone::Exile, names::COLDSTEEL_HEART, 1),
        advance_to(4, TurnStep::PrecombatMain),
        ME.casts(names::FLAME_RIFT),
        Resolve,
        ME.chooses_color(Colors::BLUE),
        ME.controls(names::COLDSTEEL_HEART, 1),
        THEM.life(40),
        THEM.has(Zone::Exile, ANGEL, 1),
        Action::Concede { player: P0 },
        wins(THEM),
    ]),
    Scenario::new("only one of two opponents survives simultaneous lethal damage in Commander")
        .seats(3)
        .format(GameFormat::Commander)
        .command_zone(P0, &[names::ISAMARU_HOUND_OF_KONDA])
        .command_zone(P1, &[names::ISAMARU_HOUND_OF_KONDA])
        .command_zone(P2, &[names::ISAMARU_HOUND_OF_KONDA])
        .life(P1, 3)
        .life(P2, 3)
        .interaction(&[names::FLAME_RIFT])
        .battlefield(P0, &[names::MOUNTAIN; 2])
        .battlefield(P1, &[ANGEL])
        .hand(P0, &[names::FLAME_RIFT])
        .actions(&[
            ME.casts(names::FLAME_RIFT),
            Resolve,
            THEM.life(40),
            THEM.has(Zone::Exile, ANGEL, 1),
            ME.life(36),
            Action::Concede { player: P0 },
            wins(THEM),
        ]),
    Scenario::new("a single replacement saves the player at negative life without a choice")
        .interaction(&[BOLT])
        .life(P1, 1)
        .battlefield(P0, &[names::MOUNTAIN])
        .battlefield(P1, &[ANGEL])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(20),
            THEM.has(Zone::Exile, ANGEL, 1),
        ]),
];

const WIN: &[Scenario] = &[
    Scenario::new("the eight artifacts can share a name other than the enchanted artifact's")
        .interaction(&[RING, ANGEL])
        .at(1, P0, TurnStep::PostcombatMain)
        .hand(P0, &[AURA])
        .battlefield(
            P0,
            &[
                LAND, LAND, LAND, LAND, RING, FLIER, FLIER, FLIER, FLIER, FLIER, FLIER, FLIER,
                FLIER,
            ],
        )
        .battlefield(P1, &[ANGEL])
        .actions(&[
            ME.casts(AURA),
            ME.targets(RING),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::Upkeep),
            ME.controls(RING, 1),
            Resolve,
            wins(ME),
        ]),
    Scenario::new("seven matching artifacts and an opponent's eighth do not win")
        .at(1, P0, TurnStep::PostcombatMain)
        .hand(P0, &[AURA])
        .battlefield(
            P0,
            &[
                LAND, LAND, LAND, LAND, FLIER, FLIER, FLIER, FLIER, FLIER, FLIER,
            ],
        )
        .battlefield(P1, &[FLIER])
        .actions(&[
            ME.casts(AURA),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.controls(FLIER, 7),
            THEM.controls(FLIER, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(ANGEL, LOSS), (AURA, WIN)];
