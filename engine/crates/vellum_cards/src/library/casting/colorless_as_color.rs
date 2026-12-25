//! Rules-library scenarios for a permission to cast an exiled card whose colored symbols
//! colorless mana may pay: "you may spend colorless mana as though it were mana of any color to
//! cast that spell" ([CR 609.4b](https://yawgatog.com/resources/magic-rules/#R6094b)).

use vellum_card::{Castings, FaceIx};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const APPROPRIATION: &str = names::ABSTRUSE_APPROPRIATION;
/// A {W}{U} creature.
const KNIGHT: &str = names::GALINAS_KNIGHT;
/// A {4}{R/P}{R/P} creature.
const DRAGON: &str = names::MOLTENSTEEL_DRAGON;
/// Gives each creature spell its controller casts emerge.
const HERIGAST: &str = names::HERIGAST_ERUPTING_NULLKITE;

/// Whether the player may cast the exiled creature now.
const fn castable(available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Exile,
        card: KNIGHT,
        available,
    })
}

/// Each colored symbol takes colorless mana or mana of its own color, and mana of another color
/// pays none.
pub const COLORLESS_AS_ANY_COLOR: &[Scenario] = &[
    Scenario::new("Two colorless mana pay {W}{U} for a card Abstruse Appropriation exiled")
        .interaction(&[KNIGHT])
        .hand(P0, &[APPROPRIATION])
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::SWAMP,
                names::WASTES,
                names::WASTES,
                names::WASTES,
                names::WASTES,
            ],
        )
        .battlefield(P1, &[KNIGHT])
        .actions(&[
            ME.casts(APPROPRIATION),
            Resolve,
            THEM.has(Zone::Exile, KNIGHT, 1),
            castable(true),
            ME.casts(KNIGHT),
            Resolve,
            ME.controls(KNIGHT, 1),
            ME.tapped(names::WASTES, 4),
        ]),
    // The white mana pays {W}, so the colorless mana has to pay {U}.
    Scenario::new("A white mana and a colorless one pay {W}{U} for the exiled card a turn later")
        .interaction(&[KNIGHT])
        .hand(P0, &[APPROPRIATION])
        .battlefield(
            P0,
            &[names::PLAINS, names::SWAMP, names::SWAMP, names::WASTES],
        )
        .battlefield(P1, &[KNIGHT])
        .actions(&[
            ME.casts(APPROPRIATION),
            Resolve,
            castable(false),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(KNIGHT),
            Resolve,
            ME.controls(KNIGHT, 1),
            ME.tapped(names::PLAINS, 1),
            ME.tapped(names::WASTES, 1),
            ME.tapped(names::SWAMP, 0),
        ]),
    Scenario::new("Mana of another color pays no symbol of the exiled card")
        .interaction(&[KNIGHT])
        .hand(P0, &[APPROPRIATION])
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::SWAMP,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .battlefield(P1, &[KNIGHT])
        .actions(&[ME.casts(APPROPRIATION), Resolve, castable(false)]),
    // A player with 1 life can pay no Phyrexian symbol with life, so mana has to (CR 107.4f).
    Scenario::new("Colorless mana pays the Phyrexian symbols of the exiled card at 1 life")
        .interaction(&[DRAGON])
        .life(P0, 1)
        .hand(P0, &[APPROPRIATION])
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::SWAMP,
                names::WASTES,
                names::WASTES,
                names::WASTES,
                names::WASTES,
            ],
        )
        .battlefield(P1, &[DRAGON])
        .actions(&[
            ME.casts(APPROPRIATION),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(DRAGON),
            Resolve,
            ME.controls(DRAGON, 1),
            ME.life(1),
            ME.tapped(names::WASTES, 4),
        ]),
    // An emerge cost is a cost of that spell too, and colorless mana pays its {U}.
    Scenario::new("A white mana and a colorless one pay the emerge cost of the exiled card")
        .interaction(&[KNIGHT, HERIGAST])
        .hand(P0, &[APPROPRIATION])
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::SWAMP,
                names::SWAMP,
                names::WASTES,
                HERIGAST,
            ],
        )
        .battlefield(P1, &[KNIGHT])
        .actions(&[
            ME.casts(APPROPRIATION),
            ME.targets(KNIGHT),
            Resolve,
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            Action::Cast {
                player: P0,
                card: KNIGHT,
                face: FaceIx::FRONT,
                costs: Castings::NONE.with_emerge(),
            },
            Resolve,
            ME.controls(KNIGHT, 1),
            ME.controls(HERIGAST, 0),
            ME.tapped(names::WASTES, 1),
        ]),
];

/// The scenarios for each card with such a permission.
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(APPROPRIATION, COLORLESS_AS_ANY_COLOR)];
