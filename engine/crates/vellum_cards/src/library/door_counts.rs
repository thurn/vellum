//! What counts the unlocked doors of Rooms, and the names among them ([CR 709.5]): a condition
//! the layers read, the size of a token, a search for a Room of another name and a way to win.
//!
//! [CR 709.5]: https://yawgatog.com/resources/magic-rules/#R7095

use vellum_card::FaceIx;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{Action, Assertion, ME, Resolve, advance_to, stack, wins};

use crate::names;

const RAGER: &str = names::RAMPAGING_SOULRAGER;
const ROOM: &str = names::GRAND_ENTRYWAY_ELEGANT_ROTUNDA;
const ROTUNDA: &str = names::ELEGANT_ROTUNDA;
const LOUNGE: &str = names::SMOKY_LOUNGE_MISTY_SALON;
const ELEVATOR: &str = names::CENTRAL_ELEVATOR_PROMISING_STAIRS;
const ELEVATOR_DOOR: &str = names::CENTRAL_ELEVATOR;
const POOL: &str = names::BOTTOMLESS_POOL_LOCKER_ROOM;
const BOLT: &str = names::LIGHTNING_BOLT;
const SPIRIT: &str = "Spirit Token";
const PLAINS: Permanent = Permanent::new(names::PLAINS);
const ISLAND: Permanent = Permanent::new(names::ISLAND);

/// "As long as there are two or more unlocked doors among Rooms you control": each half with
/// its unlocked designation is a door (see CR 709.5j), of one Room or of two, and another
/// player's Rooms are none of yours.
pub const TWO_DOORS: &[Scenario] = &[
    Scenario::new("two unlocked doors of one Room are two")
        .interaction(&[ROOM])
        .permanents(
            P0,
            &[
                Permanent::new(RAGER),
                Permanent::new(ROOM).doors(true, true),
            ],
        )
        .actions(&[ME.pt(RAGER, 4, 4)]),
    Scenario::new("one unlocked door on each of two Rooms makes two")
        .interaction(&[ROOM, LOUNGE])
        .permanents(
            P0,
            &[
                Permanent::new(RAGER),
                Permanent::new(ROOM).doors(true, false),
                Permanent::new(LOUNGE).doors(false, true),
            ],
        )
        .actions(&[ME.pt(RAGER, 4, 4)]),
    Scenario::new("Rampaging Soulrager grows as a second door is unlocked")
        .interaction(&[ROOM])
        .permanents(
            P0,
            &[
                PLAINS,
                PLAINS,
                PLAINS,
                Permanent::new(RAGER),
                Permanent::new(ROOM).doors(true, false),
            ],
        )
        .actions(&[
            ME.pt(RAGER, 1, 4),
            ME.unlocks(ROOM, ROTUNDA),
            ME.target_count(0),
            stack(1),
            Resolve,
            ME.pt(RAGER, 4, 4),
        ]),
    Scenario::new("an opponent's unlocked doors do not count")
        .interaction(&[ROOM])
        .permanents(
            P0,
            &[
                Permanent::new(RAGER),
                Permanent::new(ROOM).doors(true, false),
            ],
        )
        .permanents(P1, &[Permanent::new(ROOM).doors(true, true)])
        .actions(&[ME.pt(RAGER, 1, 4)]),
];

/// "Create an X/X blue Spirit creature token with flying, where X is the number of unlocked
/// doors among Rooms you control": Misty Salon's own door is one, its locked other half is none.
pub const SIZED_BY_DOORS: &[Scenario] = &[
    Scenario::new("Misty Salon's Spirit counts Misty Salon's own door")
        .permanents(P0, &[ISLAND, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[LOUNGE])
        .actions(&[
            ME.casts_face(LOUNGE, FaceIx::BACK),
            Resolve,
            stack(1),
            Resolve,
            ME.token_pt(SPIRIT, 1, 1),
        ]),
    Scenario::new("Misty Salon's Spirit counts each unlocked door you control and no other")
        .interaction(&[ROOM])
        .permanents(
            P0,
            &[
                ISLAND,
                PLAINS,
                PLAINS,
                PLAINS,
                Permanent::new(ROOM).doors(true, true),
            ],
        )
        .permanents(P1, &[Permanent::new(ROOM).doors(true, true)])
        .hand(P0, &[LOUNGE])
        .actions(&[
            ME.casts_face(LOUNGE, FaceIx::BACK),
            Resolve,
            stack(1),
            Resolve,
            ME.token_pt(SPIRIT, 3, 3),
        ]),
];

/// "At the beginning of your first main phase, add {R}{R}. Spend this mana only to cast Room
/// spells and unlock doors."
pub const ROOM_MANA: &[Scenario] = &[
    Scenario::new("Smoky Lounge's mana unlocks a door")
        .interaction(&[ROOM])
        .at(2, P1, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[
                PLAINS,
                Permanent::new(LOUNGE).doors(true, false),
                Permanent::new(ROOM).doors(true, false),
            ],
        )
        .library(P0, &[names::PLAINS])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            stack(1),
            Resolve,
            ME.unlocks(ROOM, ROTUNDA),
            ME.tapped(names::PLAINS, 1),
            stack(1),
            Resolve,
        ]),
    Scenario::new("Smoky Lounge's mana casts a Room spell")
        .interaction(&[ROOM])
        .at(2, P1, TurnStep::PrecombatMain)
        .permanents(P0, &[PLAINS, Permanent::new(LOUNGE).doors(true, false)])
        .hand(P0, &[ROOM])
        .library(P0, &[names::PLAINS])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            stack(1),
            Resolve,
            ME.casts(ROOM),
            ME.tapped(names::PLAINS, 1),
            Resolve,
            Resolve,
        ]),
    Scenario::new("Smoky Lounge's mana casts no spell that is not a Room")
        .interaction(&[BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(LOUNGE).doors(true, false)])
        .hand(P0, &[BOLT])
        .library(P0, &[names::PLAINS])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            stack(1),
            Resolve,
            Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Hand,
                card: BOLT,
                available: false,
            }),
        ]),
];

/// "Search your library for a Room card that doesn't have the same name as a Room you
/// control": a card in the library has both its names (see CR 709.4a), a Room on the
/// battlefield only those of its unlocked doors (see CR 709.5).
pub const ANOTHER_NAME: &[Scenario] = &[
    Scenario::new("Central Elevator finds no card that shares a name with an unlocked door")
        .interaction(&[ROOM])
        .permanents(
            P0,
            &[
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                Permanent::new(ELEVATOR).doors(false, false),
                Permanent::new(ROOM).doors(false, true),
            ],
        )
        .library(P0, &[ROOM, ELEVATOR, names::PLAINS])
        .actions(&[
            ME.unlocks(ELEVATOR, ELEVATOR_DOOR),
            Resolve,
            stack(0),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("Central Elevator finds a card that shares only a locked door's name")
        .interaction(&[ROOM])
        .permanents(
            P0,
            &[
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                Permanent::new(ELEVATOR).doors(false, false),
                Permanent::new(ROOM).doors(false, false),
            ],
        )
        .permanents(P1, &[Permanent::new(ROOM).doors(true, true)])
        .library(P0, &[ROOM, names::PLAINS])
        .actions(&[
            ME.unlocks(ELEVATOR, ELEVATOR_DOOR),
            Resolve,
            ME.picks_up_to(ROOM),
            ME.has(Zone::Hand, ROOM, 1),
        ]),
];

/// "You win the game if there are eight or more different names among unlocked doors of Rooms
/// you control": each name once, however many doors have it.
pub const EIGHT_NAMES: &[Scenario] = &[
    Scenario::new("Promising Stairs wins with eight different names")
        .interaction(&[ROOM, LOUNGE, POOL])
        .at(2, P1, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(ELEVATOR).doors(true, true),
                Permanent::new(LOUNGE).doors(true, true),
                Permanent::new(ROOM).doors(true, true),
                Permanent::new(POOL).doors(true, true),
            ],
        )
        .library(P0, &[names::PLAINS, names::ISLAND])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            stack(1),
            Resolve,
            ME.done_picking(),
            wins(ME),
        ]),
    Scenario::new("Promising Stairs counts a name once, so seven names on nine doors don't win")
        .interaction(&[ROOM, LOUNGE, POOL])
        .at(2, P1, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(ELEVATOR).doors(true, true),
                Permanent::new(LOUNGE).doors(true, true),
                Permanent::new(ROOM).doors(true, true),
                Permanent::new(ROOM).doors(true, true),
                Permanent::new(POOL).doors(true, false),
            ],
        )
        .library(P0, &[names::PLAINS, names::ISLAND])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            stack(1),
            Resolve,
            ME.done_picking(),
            stack(0),
            ME.life(20),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (RAGER, TWO_DOORS),
    (LOUNGE, SIZED_BY_DOORS),
    (LOUNGE, ROOM_MANA),
    (ELEVATOR, ANOTHER_NAME),
    (ELEVATOR, EIGHT_NAMES),
];
