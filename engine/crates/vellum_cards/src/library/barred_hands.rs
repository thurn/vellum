//! Cards that can't be played from a hand, cards their owners may play until another player's next
//! turn, a token added to artifact tokens alone, and protection from sorceries.

use vellum_engine::{Seat, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, P2, P3, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::names;
use crate::tokens::{MAP_TOKEN, TREASURE_TOKEN};

const SWORD: &str = names::SWORD_OF_WEALTH_AND_POWER;
const HELM: &str = names::WORLDWALKER_HELM;
const VESSEL: &str = names::MEMORY_VESSEL;
const BEARS: &str = names::GRIZZLY_BEARS;
const ELVES: &str = names::ELVISH_MYSTIC;
const BOLT: &str = names::LIGHTNING_BOLT;
const SLASH: &str = names::FLAME_SLASH;
const SOLDIER: &str = "Soldier Token";

/// Whether the card may be cast from the zone now.
const fn castable(player: Player, zone: Zone, card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: player.seat(),
        card,
        zone,
        available,
    })
}

/// "Equipped creature ... has protection from instants and from sorceries." A sorcery can't target
/// it ([CR 702.16b]), nor can an instant, and an ability of a creature can. The damage of a sorcery
/// that has no target is prevented ([CR 702.16e]).
///
/// [CR 702.16b]: https://yawgatog.com/resources/magic-rules/#R70216b
/// [CR 702.16e]: https://yawgatog.com/resources/magic-rules/#R70216e
const FROM_SORCERIES: &[Scenario] = &[
    Scenario::new("a sorcery and an instant can't target the equipped creature")
        .interaction(&[SLASH, BOLT, ELVES, names::PRODIGAL_SORCERER])
        .battlefield(
            P0,
            &[
                SWORD,
                ELVES,
                names::PRODIGAL_SORCERER,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[SLASH, BOLT])
        .actions(&[
            ME.activates(SWORD, 2),
            ME.targets(ELVES),
            Resolve,
            ME.pt(ELVES, 3, 3),
            // The Sorcerer is the only creature the sorcery can target.
            ME.casts(SLASH),
            Resolve,
            ME.has(Zone::Graveyard, names::PRODIGAL_SORCERER, 1),
            ME.controls(ELVES, 1),
        ]),
    Scenario::new("damage from a sorcery without a target is prevented")
        .interaction(&[names::PYROCLASM, ELVES])
        .battlefield(
            P0,
            &[
                SWORD,
                ELVES,
                BEARS,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[names::PYROCLASM, names::PYROCLASM])
        .actions(&[
            ME.activates(SWORD, 2),
            ME.targets(ELVES),
            Resolve,
            ME.casts(names::PYROCLASM),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            // Its toughness is 3, so the second would destroy it if either dealt damage.
            ME.casts(names::PYROCLASM),
            Resolve,
            ME.controls(ELVES, 1),
        ]),
];

/// "If you would create one or more artifact tokens, instead create those tokens plus an additional
/// Map token." It adds one Map to an event, however many artifact tokens there are, and none to
/// other tokens. Each Helm applies once ([CR 614.5]).
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
const ONE_MORE_MAP: &[Scenario] = &[
    Scenario::new("creature tokens come with no Map")
        .interaction(&[names::RAISE_THE_ALARM])
        .battlefield(P0, &[HELM, names::PLAINS, names::PLAINS])
        .hand(P0, &[names::RAISE_THE_ALARM])
        .actions(&[
            ME.casts(names::RAISE_THE_ALARM),
            Resolve,
            ME.controls(SOLDIER, 2),
            ME.controls(MAP_TOKEN, 0),
        ]),
    Scenario::new("two artifact tokens come with one Map from each Helm")
        .interaction(&[names::GET_LOST])
        .battlefield(P0, &[names::PLAINS, names::PLAINS])
        .hand(P0, &[names::GET_LOST])
        .battlefield(P1, &[HELM, HELM, BEARS])
        .actions(&[
            // The Bears are its only legal target.
            ME.casts(names::GET_LOST),
            Resolve,
            THEM.controls(MAP_TOKEN, 4),
            ME.controls(MAP_TOKEN, 0),
        ]),
    Scenario::new("the Helm's own copy of a Treasure comes with a Map")
        .interaction(&[SWORD])
        .permanents(
            P0,
            &[
                // It makes Treasure tokens, so the game has them.
                Permanent::new(SWORD),
                Permanent::token(TREASURE_TOKEN),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
            ],
        )
        .hand(P0, &[HELM])
        .actions(&[
            ME.casts(HELM),
            Resolve,
            ME.activates(HELM, 1),
            Resolve,
            ME.controls(TREASURE_TOKEN, 2),
            ME.controls(MAP_TOKEN, 1),
        ]),
];

/// "Until your next turn, players may play cards they exiled this way, and they can't play cards
/// from their hand." Both last through the other players' turns and end as the next turn of the
/// player who activated the ability begins, for every player. Lands and spells in a hand can't be
/// played ([CR 701.18b]); cards that something lets a player play from another zone can be.
///
/// [CR 701.18b]: https://yawgatog.com/resources/magic-rules/#R70118b
const EXILED_IN_PLACE_OF_HANDS: &[Scenario] = &[
    Scenario::new("a player plays the cards they exiled and none from their hand")
        .interaction(&[BOLT, ELVES, names::SHOCK, names::THINK_TWICE])
        .battlefield(
            P0,
            &[
                VESSEL,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[BOLT, names::SWAMP])
        .graveyard(P0, &[names::THINK_TWICE])
        .library(
            P0,
            &[
                names::FOREST,
                ELVES,
                names::SHOCK,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .library(P1, &[names::ISLAND; 12])
        .actions(&[
            ME.activates(VESSEL, 0),
            Resolve,
            ME.has(Zone::Exile, VESSEL, 1),
            ME.has_cards(Zone::Exile, 8),
            THEM.has_cards(Zone::Exile, 7),
            castable(ME, Zone::Hand, BOLT, false),
            castable(ME, Zone::Exile, names::SHOCK, true),
            castable(ME, Zone::Exile, VESSEL, false),
            castable(ME, Zone::Graveyard, names::THINK_TWICE, true),
            ME.plays(names::FOREST),
            ME.controls(names::FOREST, 1),
            ME.casts(ELVES),
            Resolve,
            ME.controls(ELVES, 1),
        ]),
    Scenario::new("an opponent plays what they exiled until the activating player's next turn")
        .interaction(&[BOLT, names::SHOCK])
        .battlefield(P0, &[VESSEL, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .library(
            P0,
            &[
                names::SHOCK,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .battlefield(P1, &[names::MOUNTAIN, names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .library(
            P1,
            &[
                names::SHOCK,
                names::SWAMP,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .actions(&[
            ME.activates(VESSEL, 0),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            castable(THEM, Zone::Hand, BOLT, false),
            THEM.plays(names::SWAMP),
            THEM.controls(names::SWAMP, 1),
            THEM.casts(names::SHOCK),
            THEM.targets_player(ME),
            Resolve,
            ME.life(18),
            advance_to(3, TurnStep::PrecombatMain),
            castable(ME, Zone::Exile, names::SHOCK, false),
            castable(ME, Zone::Hand, BOLT, true),
            ME.plays(names::ISLAND),
            ME.controls(names::ISLAND, 1),
        ]),
    Scenario::new("each of six players exiles seven cards and plays their own")
        .seats(6)
        .interaction(&[BOLT, names::SHOCK])
        .battlefield(P0, &[VESSEL])
        .library(P0, &[names::ISLAND; 10])
        .library(P2, &[names::ISLAND; 10])
        .library(P3, &[names::ISLAND; 10])
        .library(Seat::P4, &[names::ISLAND; 10])
        .library(Seat::P5, &[names::ISLAND; 10])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .library(
            P1,
            &[
                names::SHOCK,
                names::SWAMP,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .actions(&[
            ME.activates(VESSEL, 0),
            Resolve,
            THEM.has_cards(Zone::Exile, 7),
            Player(P2).has_cards(Zone::Exile, 7),
            advance_to(2, TurnStep::PrecombatMain),
            castable(THEM, Zone::Hand, BOLT, false),
            THEM.plays(names::SWAMP),
            THEM.controls(names::SWAMP, 1),
            THEM.casts(names::SHOCK),
            THEM.targets_player(Player(P2)),
            Resolve,
            Player(P2).life(18),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (SWORD, FROM_SORCERIES),
    (HELM, ONE_MORE_MAP),
    (VESSEL, EXILED_IN_PLACE_OF_HANDS),
];
