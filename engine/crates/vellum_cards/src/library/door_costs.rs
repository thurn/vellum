//! What it costs to unlock a door, and mana kept for special actions: unlocking a door ([CR
//! 116.2m]) and turning a permanent face up ([CR 116.2b]). Inquisitive Glimmer makes unlock
//! costs less, and Creeping Peeper and Overgrown Zealot make mana kept for such actions.
//!
//! [CR 116.2b]: https://yawgatog.com/resources/magic-rules/#R1162b
//! [CR 116.2m]: https://yawgatog.com/resources/magic-rules/#R1162m

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const ROOM: &str = names::GRAND_ENTRYWAY_ELEGANT_ROTUNDA;
const ENTRYWAY: &str = names::GRAND_ENTRYWAY;
const ROTUNDA: &str = names::ELEGANT_ROTUNDA;
const GLIMMER: &str = names::INQUISITIVE_GLIMMER;
const TOKEN: &str = "Glimmer Token";
const PEEPER: &str = names::CREEPING_PEEPER;
const ZEALOT: &str = names::OVERGROWN_ZEALOT;
const BEARS: &str = names::GRIZZLY_BEARS;
const MOON: &str = names::IMPRISONED_IN_THE_MOON;
const ANTHEM: &str = names::GLORIOUS_ANTHEM;
const LANCER: &str = names::DARU_LANCER;
const PLAINS: Permanent = Permanent::new(names::PLAINS);
const LOCKED_ROOM: Permanent = Permanent::new(ROOM).doors(false, false);

/// A reduction takes off generic mana only, and never more than there is ([CR 601.2f],
/// [CR 118.7a]): "Effects that reduce a cost by an amount of generic mana affect only the
/// generic mana component of that cost."
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
/// [CR 118.7a]: https://yawgatog.com/resources/magic-rules/#R1187a
pub const UNLOCK_COSTS: &[Scenario] = &[
    Scenario::new("an unlock cost you pay costs {1} less")
        .interaction(&[ROOM])
        .permanents(P0, &[PLAINS, PLAINS, Permanent::new(GLIMMER), LOCKED_ROOM])
        .actions(&[
            ME.unlocks(ROOM, ENTRYWAY),
            ME.tapped(names::PLAINS, 1),
            Resolve,
            ME.controls(TOKEN, 1),
        ]),
    Scenario::new("two reductions of an unlock cost add up")
        .interaction(&[ROOM])
        .permanents(
            P0,
            &[
                PLAINS,
                PLAINS,
                PLAINS,
                Permanent::new(GLIMMER),
                Permanent::new(GLIMMER),
                Permanent::new(ROOM),
            ],
        )
        .actions(&[
            ME.unlocks(ROOM, ROTUNDA),
            ME.tapped(names::PLAINS, 1),
            ME.target_count(0),
        ]),
    Scenario::new("reductions of an unlock cost leave its colored mana")
        .interaction(&[ROOM])
        .permanents(
            P0,
            &[
                PLAINS,
                PLAINS,
                Permanent::new(GLIMMER),
                Permanent::new(GLIMMER),
                LOCKED_ROOM,
            ],
        )
        .actions(&[ME.unlocks(ROOM, ENTRYWAY), ME.tapped(names::PLAINS, 1)]),
    Scenario::new("an opponent's reduction does not change what you pay to unlock a door")
        .interaction(&[ROOM])
        .permanents(P0, &[PLAINS, PLAINS, PLAINS, LOCKED_ROOM])
        .permanents(P1, &[Permanent::new(GLIMMER)])
        .actions(&[
            ME.unlocks(ROOM, ENTRYWAY),
            ME.tapped(names::PLAINS, 2),
            Resolve,
            ME.controls(TOKEN, 1),
        ]),
];

/// "Some spells or abilities that produce mana restrict how that mana can be spent" ([CR
/// 106.6]). The mana here pays for the special actions its ability names, and for the spells it
/// names and no others.
///
/// [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
pub const PEEPER_MANA: &[Scenario] = &[
    Scenario::new("mana for special actions unlocks a door")
        .interaction(&[ROOM])
        .permanents(P0, &[PLAINS, Permanent::new(PEEPER), LOCKED_ROOM])
        .actions(&[
            ME.unlocks(ROOM, ENTRYWAY),
            ME.tapped(names::PLAINS, 1),
            ME.tapped(PEEPER, 1),
            Resolve,
            ME.controls(TOKEN, 1),
        ]),
    Scenario::new("mana for special actions turns a manifested creature face up")
        .permanents(
            P0,
            &[
                Permanent::new(names::FOREST),
                Permanent::new(PEEPER),
                Permanent::new(BEARS).manifested(),
            ],
        )
        .actions(&[
            Action::TurnFaceUp {
                player: P0,
                card: BEARS,
            },
            ME.face_down(BEARS, 0),
            ME.tapped(PEEPER, 1),
        ]),
    Scenario::new("mana for special actions pays a morph cost")
        .interaction(&[LANCER])
        .permanents(
            P0,
            &[
                PLAINS,
                PLAINS,
                PLAINS,
                Permanent::new(PEEPER),
                Permanent::new(LANCER).face_down(),
            ],
        )
        .actions(&[
            Action::TurnFaceUp {
                player: P0,
                card: LANCER,
            },
            ME.face_down(LANCER, 0),
            ME.tapped(PEEPER, 1),
        ]),
    Scenario::new("mana for special actions turns a manifested land face up")
        .at(1, P1, TurnStep::PrecombatMain)
        .interaction(&[MOON])
        .permanents(
            P0,
            &[
                Permanent::new(names::FOREST),
                Permanent::new(PEEPER),
                Permanent::new(BEARS).manifested().tapped(),
            ],
        )
        .battlefield(P1, &[names::ISLAND; 3])
        .hand(P1, &[MOON])
        .actions(&[
            THEM.casts(MOON),
            THEM.targets(BEARS),
            Resolve,
            THEM.passes(),
            ME.creature(BEARS, false),
            Action::TurnFaceUp {
                player: P0,
                card: BEARS,
            },
            ME.face_down(BEARS, 0),
            ME.tapped(PEEPER, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
        ]),
    Scenario::new("mana for enchantment spells casts one")
        .interaction(&[ANTHEM])
        .permanents(P0, &[PLAINS, PLAINS, Permanent::new(PEEPER)])
        .hand(P0, &[ANTHEM])
        .actions(&[
            ME.casts(ANTHEM),
            Resolve,
            ME.controls(ANTHEM, 1),
            ME.tapped(PEEPER, 1),
        ]),
    Scenario::new("mana for enchantment spells casts no creature spell")
        .permanents(P0, &[Permanent::new(names::FOREST), Permanent::new(PEEPER)])
        .hand(P0, &[BEARS, names::FOREST])
        .actions(&[Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card: BEARS,
            available: false,
        })]),
];

/// A permanent with an ability for mana of any use and another for more mana kept for turning
/// permanents face up taps for the one the payment can use.
pub const ZEALOT_MANA: &[Scenario] = &[
    Scenario::new("two mana kept for turning face up pay a whole cost")
        .permanents(
            P0,
            &[Permanent::new(ZEALOT), Permanent::new(BEARS).manifested()],
        )
        .actions(&[
            Action::TurnFaceUp {
                player: P0,
                card: BEARS,
            },
            ME.face_down(BEARS, 0),
            ME.tapped(ZEALOT, 1),
        ]),
    Scenario::new("mana kept for turning permanents face up pays for a manifested land")
        .at(1, P1, TurnStep::PrecombatMain)
        .interaction(&[MOON])
        .permanents(
            P0,
            &[
                Permanent::new(ZEALOT),
                Permanent::new(BEARS).manifested().tapped(),
            ],
        )
        .battlefield(P1, &[names::ISLAND; 3])
        .hand(P1, &[MOON])
        .actions(&[
            THEM.casts(MOON),
            THEM.targets(BEARS),
            Resolve,
            THEM.passes(),
            ME.creature(BEARS, false),
            Action::TurnFaceUp {
                player: P0,
                card: BEARS,
            },
            ME.face_down(BEARS, 0),
            ME.tapped(ZEALOT, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
        ]),
    Scenario::new("mana kept for turning face up casts no spell")
        .permanents(P0, &[Permanent::new(ZEALOT)])
        .hand(P0, &[BEARS, names::FOREST])
        .actions(&[Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card: BEARS,
            available: false,
        })]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (GLIMMER, UNLOCK_COSTS),
    (PEEPER, PEEPER_MANA),
    (ZEALOT, ZEALOT_MANA),
];
