//! A creature that returns to the battlefield face down as it dies, under the control of whoever
//! controlled it ([CR 708.3]) and not of its owner, and does something as it is turned face up
//! again (Ashcloud Phoenix). Also one that gets counters as it is turned face up ([CR 708.11]),
//! however that happens, and counts all its counters as it dies ([CR 603.10a], Hooded Hydra).
//!
//! [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
//! [CR 708.3]: https://yawgatog.com/resources/magic-rules/#R7083
//! [CR 708.11]: https://yawgatog.com/resources/magic-rules/#R70811

use vellum_card::{CounterKind, DecisionKind, FaceIx, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::names;

const PHOENIX: &str = names::ASHCLOUD_PHOENIX;
const HYDRA: &str = names::HOODED_HYDRA;
const SNAKE: &str = "Snake Token";
const BOLT: &str = names::LIGHTNING_BOLT;
const MURDER: &str = names::MURDER;
/// "Destroy all creatures. They can't be regenerated."
const WRATH: &str = names::WRATH_OF_GOD;
/// "Exile target card from a graveyard. Draw a card."
const CREMATE: &str = names::CREMATE;
/// "Gain control of target creature until end of turn."
const BORROW: &str = names::TURN_AGAINST;
/// "{1}{G}: Reveal target face-down permanent. If it's a creature card, you may turn it face up."
const SHRIEKER: &str = names::HAUNTWOODS_SHRIEKER;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;

/// Player 0 turns `card` face up.
const fn turn_up(card: &'static str) -> Action {
    Action::TurnFaceUp { player: P0, card }
}

/// "When this creature dies, return it to the battlefield face down under your control." and "When
/// this creature is turned face up, it deals 2 damage to each player."
pub const PHOENIX_RETURNS: &[Scenario] = &[
    Scenario::new("Ashcloud Phoenix returns face down and is turned up for its morph cost")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN; 7])
        .permanents(P0, &[Permanent::new(PHOENIX)])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(PHOENIX),
            Resolve,
            ME.has(Zone::Graveyard, PHOENIX, 1),
            stack(1),
            Resolve,
            ME.has(Zone::Graveyard, PHOENIX, 0),
            ME.face_down(PHOENIX, 1),
            ME.pt(PHOENIX, 2, 2),
            turn_up(PHOENIX),
            ME.face_down(PHOENIX, 0),
            ME.pt(PHOENIX, 4, 1),
            stack(1),
            ME.life(20),
            Resolve,
            ME.life(18),
            THEM.life(18),
        ]),
    Scenario::new("Ashcloud Phoenix exiled from the graveyard in response does not return")
        .interaction(&[BOLT, CREMATE])
        .battlefield(P0, &[MOUNTAIN])
        .permanents(P0, &[Permanent::new(PHOENIX)])
        .battlefield(P1, &[SWAMP])
        .hand(P0, &[BOLT])
        .hand(P1, &[CREMATE])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(PHOENIX),
            Resolve,
            ME.passes(),
            THEM.casts(CREMATE),
            THEM.targets(PHOENIX),
            Resolve,
            ME.has(Zone::Exile, PHOENIX, 1),
            stack(0),
            ME.has(Zone::Exile, PHOENIX, 1),
            ME.controls(PHOENIX, 0),
        ]),
    // It goes to its owner's graveyard, and the player who controlled it gets it back.
    Scenario::new("A borrowed Ashcloud Phoenix returns under the control of who borrowed it")
        .interaction(&[BOLT, BORROW])
        .battlefield(P0, &[MOUNTAIN; 12])
        .battlefield(P1, &[PHOENIX])
        .hand(P0, &[BORROW, BOLT])
        .actions(&[
            ME.casts(BORROW),
            Resolve,
            ME.controls(PHOENIX, 1),
            ME.casts(BOLT),
            ME.targets(PHOENIX),
            Resolve,
            THEM.has(Zone::Graveyard, PHOENIX, 1),
            Resolve,
            THEM.has(Zone::Graveyard, PHOENIX, 0),
            THEM.controls(PHOENIX, 0),
            ME.controls(PHOENIX, 1),
            ME.face_down(PHOENIX, 1),
            turn_up(PHOENIX),
            Resolve,
            ME.life(18),
            THEM.life(18),
            ME.controls(PHOENIX, 1),
        ]),
    Scenario::new("Two Ashcloud Phoenixes that die together both return")
        .interaction(&[WRATH])
        .battlefield(P0, &[PLAINS; 4])
        .permanents(P0, &[Permanent::new(PHOENIX), Permanent::new(PHOENIX)])
        .hand(P0, &[WRATH])
        .actions(&[
            ME.casts(WRATH),
            Resolve,
            ME.has(Zone::Graveyard, PHOENIX, 2),
            stack(2),
            Resolve,
            ME.face_down(PHOENIX, 1),
            ME.has(Zone::Graveyard, PHOENIX, 1),
            Resolve,
            ME.face_down(PHOENIX, 2),
            ME.has(Zone::Graveyard, PHOENIX, 0),
        ]),
    // It has no abilities as it dies (CR 708.2a).
    Scenario::new("Ashcloud Phoenix that dies face down stays in the graveyard")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN; 4])
        .hand(P0, &[PHOENIX, BOLT])
        .actions(&[
            ME.casts_face(PHOENIX, FaceIx::DOWN),
            Resolve,
            ME.pt(PHOENIX, 2, 2),
            ME.casts(BOLT),
            ME.targets(PHOENIX),
            Resolve,
            stack(0),
            ME.has(Zone::Graveyard, PHOENIX, 1),
        ]),
];

/// "This creature enters with X +1/+1 counters on it.", "When this creature dies, create a 1/1
/// green Snake creature token for each +1/+1 counter on it." and "As this creature is turned face
/// up, put five +1/+1 counters on it."
pub const HYDRA_COUNTERS: &[Scenario] = &[
    Scenario::new("Hooded Hydra cast for three leaves three Snakes as it dies")
        .interaction(&[BOLT])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, MOUNTAIN])
        .hand(P0, &[HYDRA, BOLT])
        .actions(&[
            ME.casts(HYDRA),
            ME.x(3),
            Resolve,
            ME.counters(HYDRA, CounterKind::PlusOne, 3),
            ME.pt(HYDRA, 3, 3),
            ME.casts(BOLT),
            ME.targets(HYDRA),
            Resolve,
            Resolve,
            ME.controls(SNAKE, 3),
            ME.token_pt(SNAKE, 1, 1),
        ]),
    Scenario::new("Hooded Hydra cast for zero dies at once and leaves no Snake")
        .battlefield(P0, &[FOREST; 2])
        .hand(P0, &[HYDRA])
        .actions(&[
            ME.casts(HYDRA),
            Resolve,
            ME.has(Zone::Graveyard, HYDRA, 1),
            Resolve,
            stack(0),
            ME.controls(SNAKE, 0),
        ]),
    // A 0/0 that is turned face up lives, since the counters are there at once.
    Scenario::new("Hooded Hydra turned up has five counters without the stack and leaves five")
        .interaction(&[MURDER])
        .battlefield(P0, &[FOREST; 8])
        .permanents(
            P0,
            &[
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
            ],
        )
        .hand(P0, &[HYDRA, MURDER])
        .actions(&[
            ME.casts_face(HYDRA, FaceIx::DOWN),
            Resolve,
            ME.pt(HYDRA, 2, 2),
            ME.counters(HYDRA, CounterKind::PlusOne, 0),
            turn_up(HYDRA),
            stack(0),
            ME.counters(HYDRA, CounterKind::PlusOne, 5),
            ME.pt(HYDRA, 5, 5),
            ME.casts(MURDER),
            Resolve,
            Resolve,
            ME.controls(SNAKE, 5),
        ]),
    // The ruling: "If Hooded Hydra is face down and it's turned face up some other way than by
    // having its morph cost paid, the last ability will still apply."
    Scenario::new("Hooded Hydra turned face up by an effect gets its five counters")
        .interaction(&[SHRIEKER])
        .battlefield(P0, &[SHRIEKER, FOREST, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[HYDRA])
        .actions(&[
            ME.casts_face(HYDRA, FaceIx::DOWN),
            Resolve,
            ME.activates(SHRIEKER, 1),
            Resolve,
            ME.yes(),
            ME.counters(HYDRA, CounterKind::PlusOne, 5),
            ME.pt(HYDRA, 5, 5),
        ]),
    Scenario::new("A manifested Hooded Hydra turned up for its mana cost gets five counters")
        .battlefield(P0, &[FOREST; 2])
        .permanents(P0, &[Permanent::new(HYDRA).manifested()])
        .actions(&[
            turn_up(HYDRA),
            stack(0),
            ME.counters(HYDRA, CounterKind::PlusOne, 5),
            ME.tapped(FOREST, 2),
        ]),
    Scenario::new("Hooded Hydra that dies face down leaves no Snake")
        .interaction(&[BOLT])
        .battlefield(P0, &[FOREST, FOREST, FOREST, MOUNTAIN])
        .hand(P0, &[HYDRA, BOLT])
        .actions(&[
            ME.casts_face(HYDRA, FaceIx::DOWN),
            Resolve,
            ME.casts(BOLT),
            ME.targets(HYDRA),
            Resolve,
            stack(0),
            ME.has(Zone::Graveyard, HYDRA, 1),
            ME.controls(SNAKE, 0),
        ]),
    Scenario::new("Two Hooded Hydras that die together each count their own counters")
        .interaction(&[WRATH])
        .battlefield(P0, &[PLAINS; 4])
        .permanents(
            P0,
            &[
                Permanent::new(HYDRA).counters(CounterKind::PlusOne, 1),
                Permanent::new(HYDRA).counters(CounterKind::PlusOne, 3),
            ],
        )
        .hand(P0, &[WRATH])
        .actions(&[
            ME.casts(WRATH),
            Resolve,
            ME.chooses(DecisionKind::TriggerOrder, HYDRA),
            stack(2),
            Resolve,
            Resolve,
            ME.controls(SNAKE, 4),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(PHOENIX, PHOENIX_RETURNS), (HYDRA, HYDRA_COUNTERS)];
