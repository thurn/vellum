//! Effects that unlock or lock a door of a Room ([CR 709.5f], [CR 709.5g]), with nothing paid:
//! which door is chosen, what triggers, and what a locked door takes away. Rampaging Soulrager is
//! 4/4 while its controller has two unlocked doors and 1/4 otherwise, which shows each change.
//!
//! [CR 709.5f]: https://yawgatog.com/resources/magic-rules/#R7095f
//! [CR 709.5g]: https://yawgatog.com/resources/magic-rules/#R7095g

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{Action, ME, Pick, Resolve, THEM, advance_to, stack};

use crate::names;

const ROOM: &str = names::GRAND_ENTRYWAY_ELEGANT_ROTUNDA;
const ENTRYWAY: &str = names::GRAND_ENTRYWAY;
const ROTUNDA: &str = names::ELEGANT_ROTUNDA;
const KEYBEARER: &str = names::GHOSTLY_KEYBEARER;
const KEYS: &str = names::KEYS_TO_THE_HOUSE;
const DANCERS: &str = names::GHOSTLY_DANCERS;
const MARINA: &str = names::MARINA_VENDRELL;
const RAGER: &str = names::RAMPAGING_SOULRAGER;
const ANTHEM: &str = names::GLORIOUS_ANTHEM;
const GLIMMER: &str = "Glimmer Token";
const SPIRIT: &str = "Spirit Token";
const BEARS: &str = names::GRIZZLY_BEARS;
const PLAINS: Permanent = Permanent::new(names::PLAINS);

/// Keybearer attacks and deals its damage, and its ability targets the Room, the one
/// it can.
const HITS: [Action; 4] = [
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(KEYBEARER),
    ME.target_count(1),
];

/// "Unlock a locked door of up to one target Room you control": the one locked door without a
/// question, either of two, and none of a Room with both doors unlocked. The door's own ability
/// triggers as it does when its cost is paid (see CR 709.5h).
pub const UNLOCKED: &[Scenario] = &[
    Scenario::new("the one locked door of the Room is unlocked, and its ability triggers")
        .interaction(&[ROOM])
        .permanents(
            P0,
            &[
                Permanent::new(KEYBEARER),
                Permanent::new(ROOM).doors(false, true),
            ],
        )
        .actions(&[
            HITS[0],
            HITS[1],
            HITS[2],
            HITS[3],
            stack(1),
            Resolve,
            stack(1),
            Resolve,
            ME.controls(GLIMMER, 1),
            THEM.life(17),
        ]),
    Scenario::new("the controller chooses which of two locked doors to unlock")
        .interaction(&[ROOM])
        .permanents(
            P0,
            &[
                Permanent::new(KEYBEARER),
                Permanent::new(ROOM).doors(false, false),
            ],
        )
        .actions(&[
            HITS[0],
            HITS[1],
            HITS[2],
            HITS[3],
            Resolve,
            ME.picks_door(ROOM, ENTRYWAY),
            Resolve,
            ME.controls(GLIMMER, 1),
        ]),
    Scenario::new("a Room with both doors unlocked has none to unlock")
        .interaction(&[ROOM])
        .permanents(
            P0,
            &[
                Permanent::new(KEYBEARER),
                Permanent::new(ROOM).doors(true, true),
            ],
        )
        .actions(&[
            HITS[0],
            HITS[1],
            HITS[2],
            HITS[3],
            Resolve,
            stack(0),
            ME.controls(GLIMMER, 0),
        ]),
];

/// "Lock or unlock a door of target Room you control": one door in all, locked or unlocked.
/// Locking one triggers nothing (see CR 709.5g), and a door that was locked can be unlocked again,
/// which triggers its ability again.
pub const LOCKED: &[Scenario] = &[
    Scenario::new("an unlocked door is locked, which triggers nothing")
        .interaction(&[ROOM, RAGER])
        .permanents(
            P0,
            &[
                PLAINS,
                PLAINS,
                PLAINS,
                Permanent::new(KEYS),
                Permanent::new(RAGER),
                Permanent::new(ROOM).doors(true, true),
            ],
        )
        .actions(&[
            ME.pt(RAGER, 4, 4),
            ME.activates(KEYS, 1),
            Resolve,
            ME.picks_door(ROOM, ROTUNDA),
            stack(0),
            ME.pt(RAGER, 1, 4),
            ME.has(Zone::Graveyard, KEYS, 1),
        ]),
    Scenario::new("a locked door is unlocked by the same words")
        .interaction(&[ROOM, RAGER])
        .permanents(
            P0,
            &[
                PLAINS,
                PLAINS,
                PLAINS,
                Permanent::new(KEYS),
                Permanent::new(RAGER),
                Permanent::new(ROOM).doors(false, true),
            ],
        )
        .actions(&[
            ME.pt(RAGER, 1, 4),
            ME.activates(KEYS, 1),
            Resolve,
            ME.picks_door(ROOM, ENTRYWAY),
            Resolve,
            ME.controls(GLIMMER, 1),
            ME.pt(RAGER, 4, 4),
        ]),
    Scenario::new("a door that was locked is unlocked again, and its ability triggers again")
        .interaction(&[ROOM])
        .permanents(
            P0,
            &[
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                Permanent::new(KEYS),
                Permanent::new(ROOM).doors(true, true),
            ],
        )
        .actions(&[
            ME.activates(KEYS, 1),
            Resolve,
            ME.picks_door(ROOM, ENTRYWAY),
            ME.controls(GLIMMER, 0),
            ME.unlocks(ROOM, ENTRYWAY),
            Resolve,
            ME.controls(GLIMMER, 1),
        ]),
];

/// "{T}: Lock or unlock a door of target Room you control", and "Put all enchantment cards from
/// among them into your hand and the rest on the bottom of your library in a random order."
pub const MARINAS: &[Scenario] = &[
    Scenario::new("a door is locked by a creature's ability")
        .interaction(&[ROOM, RAGER])
        .permanents(
            P0,
            &[
                Permanent::new(MARINA),
                Permanent::new(RAGER),
                Permanent::new(ROOM).doors(true, true),
            ],
        )
        .actions(&[
            ME.activates(MARINA, 1),
            Resolve,
            ME.picks_door(ROOM, ENTRYWAY),
            ME.pt(RAGER, 1, 4),
            ME.tapped(MARINA, 1),
        ]),
    Scenario::new("each enchantment card among the seven goes to the hand and the rest under")
        .interaction(&[ROOM, ANTHEM])
        .permanents(
            P0,
            &[
                PLAINS,
                Permanent::new(names::ISLAND),
                Permanent::new(names::SWAMP),
                Permanent::new(names::MOUNTAIN),
                Permanent::new(names::FOREST),
            ],
        )
        .hand(P0, &[MARINA])
        .library(
            P0,
            &[
                BEARS,
                ROOM,
                BEARS,
                names::PLAINS,
                ANTHEM,
                BEARS,
                BEARS,
                // The eighth card is not revealed.
                ANTHEM,
            ],
        )
        .actions(&[
            ME.casts(MARINA),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, ROOM, 1),
            ME.has(Zone::Hand, ANTHEM, 1),
            ME.has_cards(Zone::Hand, 2),
            ME.library_top(&[ANTHEM]),
            ME.has_cards(Zone::Library, 6),
        ]),
];

/// The place of "return an enchantment card" and of "unlock a locked door" among what Ghostly
/// Dancers may do.
const RETURN: Action = ME.answers(DecisionKind::Mode, Pick::Number { n: 0 });
const UNLOCK: Action = ME.answers(DecisionKind::Mode, Pick::Number { n: 1 });

const FIVE_PLAINS: [Permanent; 5] = [PLAINS; 5];

/// "Return an enchantment card from your graveyard to your hand or unlock a locked door of a Room
/// you control": chosen as the ability resolves (see CR 608.2d), with no question where only one of
/// the two can be done. "Whenever you fully unlock a Room" follows an effect as it does a payment.
pub const EITHER: &[Scenario] = &[
    Scenario::new("the first of two possible instructions is followed alone")
        .interaction(&[ROOM, ANTHEM])
        .permanents(
            P0,
            &[
                FIVE_PLAINS[0],
                FIVE_PLAINS[1],
                FIVE_PLAINS[2],
                FIVE_PLAINS[3],
                FIVE_PLAINS[4],
                Permanent::new(ROOM).doors(false, true),
            ],
        )
        .hand(P0, &[DANCERS])
        .graveyard(P0, &[ANTHEM])
        .actions(&[
            ME.casts(DANCERS),
            Resolve,
            Resolve,
            RETURN,
            stack(0),
            ME.has(Zone::Hand, ANTHEM, 1),
            ME.controls(GLIMMER, 0),
            ME.controls(SPIRIT, 0),
        ]),
    Scenario::new("the second of two possible instructions is followed alone")
        .interaction(&[ROOM, ANTHEM])
        .permanents(
            P0,
            &[
                FIVE_PLAINS[0],
                FIVE_PLAINS[1],
                FIVE_PLAINS[2],
                FIVE_PLAINS[3],
                FIVE_PLAINS[4],
                Permanent::new(ROOM).doors(false, false),
                Permanent::new(ROOM).doors(true, true),
            ],
        )
        .hand(P0, &[DANCERS])
        .graveyard(P0, &[ANTHEM])
        .actions(&[
            ME.casts(DANCERS),
            Resolve,
            Resolve,
            UNLOCK,
            ME.picks_door(ROOM, ROTUNDA),
            ME.target_count(0),
            stack(1),
            Resolve,
            ME.has(Zone::Graveyard, ANTHEM, 1),
            ME.controls(SPIRIT, 0),
        ]),
    Scenario::new("an impossible instruction is not offered, and a full unlock triggers Eerie")
        .interaction(&[ROOM])
        .permanents(
            P0,
            &[
                FIVE_PLAINS[0],
                FIVE_PLAINS[1],
                FIVE_PLAINS[2],
                FIVE_PLAINS[3],
                FIVE_PLAINS[4],
                Permanent::new(ROOM).doors(true, false),
            ],
        )
        .hand(P0, &[DANCERS])
        .graveyard(P0, &[BEARS])
        .actions(&[
            ME.casts(DANCERS),
            Resolve,
            Resolve,
            ME.chooses(DecisionKind::TriggerOrder, DANCERS),
            ME.target_count(0),
            stack(2),
            Resolve,
            Resolve,
            ME.controls(SPIRIT, 1),
        ]),
    Scenario::new("with neither instruction possible the ability does nothing")
        .interaction(&[ROOM])
        .permanents(
            P0,
            &[
                FIVE_PLAINS[0],
                FIVE_PLAINS[1],
                FIVE_PLAINS[2],
                FIVE_PLAINS[3],
                FIVE_PLAINS[4],
            ],
        )
        .permanents(P1, &[Permanent::new(ROOM).doors(false, false)])
        .hand(P0, &[DANCERS])
        .actions(&[ME.casts(DANCERS), Resolve, Resolve, stack(0)]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (KEYBEARER, UNLOCKED),
    (KEYS, LOCKED),
    (MARINA, MARINAS),
    (DANCERS, EITHER),
];
