//! Choices and their effects among three players: mana that every player may pay together
//! ([`vellum_card::ChoiceEffect::JoinMana`]), two players chosen as a permanent enters
//! ([`vellum_card::ChosenKind::TwoPlayers`]), an opponent chosen anew by each sentence
//! ([`vellum_card::Players::YouAndChosen`]) and the player to your right
//! ([`vellum_card::Players::RightOfController`]).

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{Player, Resolve};

use crate::names;

const AGLOW: &str = names::MINDS_AGLOW;
const SOWER: &str = names::SOWER_OF_DISCORD;
const OFFERING: &str = names::SYLVAN_OFFERING;
const ROPE: &str = names::HITHLAIN_ROPE;
const PATH: &str = names::HOMEWARD_PATH;
const EXPLORER: &str = names::ORESKOS_EXPLORER;
const ORACLE: &str = names::SANDSTONE_ORACLE;
const ORNAMENT: &str = names::BONDERS_ORNAMENT;
const BOLT: &str = names::LIGHTNING_BOLT;
const BEARS: &str = names::GRIZZLY_BEARS;

/// Three players on the turn of the second, so that turn order from the active player is not seat
/// order, each with cards to draw.
const TABLE: Scenario = Scenario::new("table")
    .seats(3)
    .at(2, P1, TurnStep::PrecombatMain)
    .library(P0, &[names::PLAINS; 9])
    .library(P1, &[names::ISLAND; 9])
    .library(P2, &[names::FOREST; 9]);

/// The caster pays first, then the others in turn order. A player with no mana is not asked, and
/// draws as many cards as the others do.
const MANA_JOINED: &[Scenario] = &[
    TABLE
        .titled(
            "Minds Aglow adds up what each player pays, and one who can pay nothing still draws",
        )
        .battlefield(P1, &[names::ISLAND; 3])
        .battlefield(P2, &[names::FOREST; 2])
        .hand(P1, &[AGLOW])
        .actions(&[
            Player(P1).casts(AGLOW),
            Resolve,
            Player(P1).chooses_number(2),
            Player(P2).chooses_number(1),
            Player(P0).has_cards(Zone::Hand, 3),
            Player(P1).has_cards(Zone::Hand, 3),
            Player(P2).has_cards(Zone::Hand, 3),
        ]),
    TABLE
        .titled("Minds Aglow counts a player who pays nothing as zero")
        .battlefield(P0, &[names::PLAINS; 2])
        .battlefield(P1, &[names::ISLAND; 2])
        .battlefield(P2, &[names::FOREST; 2])
        .hand(P1, &[AGLOW])
        .actions(&[
            Player(P1).casts(AGLOW),
            Resolve,
            Player(P1).chooses_number(0),
            Player(P2).chooses_number(0),
            Player(P0).chooses_number(2),
            Player(P0).has_cards(Zone::Hand, 2),
            Player(P1).has_cards(Zone::Hand, 2),
            Player(P2).has_cards(Zone::Hand, 2),
        ]),
    TABLE
        .titled("Minds Aglow draws nothing where every player pays nothing")
        .battlefield(P1, &[names::ISLAND; 2])
        .battlefield(P2, &[names::FOREST])
        // A land to play keeps the turn from moving on to the next draw.
        .hand(P1, &[AGLOW, names::ISLAND])
        .actions(&[
            Player(P1).casts(AGLOW),
            Resolve,
            Player(P1).chooses_number(0),
            Player(P2).chooses_number(0),
            Player(P0).has_cards(Zone::Hand, 0),
            Player(P1).has_cards(Zone::Hand, 1),
            Player(P2).has_cards(Zone::Hand, 0),
        ]),
];

/// Damage to either chosen player costs the other as much life, which is no damage, so it doesn't
/// come back. Damage to the third player does nothing.
const TWO_CHOSEN: &[Scenario] = &[
    TABLE
        .titled("Sower of Discord mirrors damage between the two players chosen, and only them")
        .interaction(&[BOLT])
        .battlefield(P1, &[names::SWAMP; 6])
        .battlefield(P0, &[names::MOUNTAIN; 4])
        .hand(P1, &[SOWER])
        // One more than is cast, so that P0 can always respond and nothing resolves unasked.
        .hand(P0, &[BOLT; 4])
        .actions(&[
            Player(P1).casts(SOWER),
            Resolve,
            Player(P1).chooses_player(Player(P2)),
            Player(P1).chooses_player(Player(P0)),
            Player(P0).casts(BOLT),
            Player(P0).targets_player(Player(P2)),
            Resolve,
            Resolve,
            Player(P0).life(17),
            Player(P1).life(20),
            Player(P2).life(17),
            Player(P1).passes(),
            Player(P0).casts(BOLT),
            Player(P0).targets_player(Player(P0)),
            Resolve,
            Resolve,
            Player(P0).life(14),
            Player(P1).life(20),
            Player(P2).life(14),
            Player(P1).passes(),
            Player(P0).casts(BOLT),
            Player(P0).targets_player(Player(P1)),
            Resolve,
            Player(P0).life(14),
            Player(P1).life(17),
            Player(P2).life(14),
        ]),
    TABLE
        .titled("Two Sowers of Discord each keep their own two players")
        .interaction(&[BOLT])
        .battlefield(P1, &[names::SWAMP; 12])
        .battlefield(P0, &[names::MOUNTAIN; 2])
        .hand(P1, &[SOWER, SOWER])
        .hand(P0, &[BOLT; 2])
        .actions(&[
            Player(P1).casts(SOWER),
            Resolve,
            Player(P1).chooses_player(Player(P1)),
            Player(P1).chooses_player(Player(P2)),
            Player(P1).casts(SOWER),
            Resolve,
            Player(P1).chooses_player(Player(P0)),
            Player(P1).chooses_player(Player(P2)),
            Player(P0).casts(BOLT),
            Player(P0).targets_player(Player(P1)),
            Resolve,
            Resolve,
            Player(P0).life(20),
            Player(P1).life(17),
            Player(P2).life(17),
        ]),
];

/// Each sentence has its own choice of an opponent, the same one or another.
const CHOSEN_TWICE: &[Scenario] = &[
    TABLE
        .titled("Sylvan Offering's second opponent need not be its first")
        .battlefield(P1, &[names::FOREST; 3])
        .hand(P1, &[OFFERING])
        .actions(&[
            Player(P1).casts(OFFERING),
            Player(P1).x(2),
            Resolve,
            Player(P1).chooses_player(Player(P0)),
            Player(P1).chooses_player(Player(P2)),
            Player(P1).controls("Treefolk Token", 1),
            Player(P1).controls("Elf Warrior Token", 2),
            Player(P0).controls("Treefolk Token", 1),
            Player(P0).controls("Elf Warrior Token", 0),
            Player(P2).controls("Treefolk Token", 0),
            Player(P2).controls("Elf Warrior Token", 2),
        ]),
    TABLE
        .titled("Sylvan Offering may choose one opponent twice")
        .battlefield(P1, &[names::FOREST; 2])
        .hand(P1, &[OFFERING])
        .actions(&[
            Player(P1).casts(OFFERING),
            Player(P1).x(1),
            Resolve,
            Player(P1).chooses_player(Player(P0)),
            Player(P1).chooses_player(Player(P0)),
            Player(P1).controls("Treefolk Token", 1),
            Player(P1).controls("Elf Warrior Token", 1),
            Player(P0).controls("Treefolk Token", 1),
            Player(P0).controls("Elf Warrior Token", 1),
            Player(P2).controls("Treefolk Token", 0),
            Player(P2).controls("Elf Warrior Token", 0),
        ]),
];

/// Only the hand of the opponent chosen counts, however many cards another holds.
const ONE_HAND: &[Scenario] = &[TABLE
    .titled("Sandstone Oracle counts the hand of the opponent chosen alone")
    .battlefield(P1, &[names::ISLAND; 7])
    .hand(P1, &[ORACLE, names::ISLAND])
    .hand(P0, &[names::PLAINS; 2])
    .hand(P2, &[names::FOREST; 4])
    .actions(&[
        Player(P1).casts(ORACLE),
        Resolve,
        Resolve,
        Player(P1).chooses_player(Player(P2)),
        Player(P1).has_cards(Zone::Hand, 4),
        Player(P2).has_cards(Zone::Hand, 4),
    ])];

/// The player to the right is the one whose turn came before.
const TO_THE_RIGHT: &[Scenario] = &[TABLE
    .titled("Hithlain Rope goes to the player to its controller's right")
    .battlefield(P1, &[ROPE, names::ISLAND, names::ISLAND])
    .actions(&[
        Player(P1).activates(ROPE, 2),
        Resolve,
        Player(P1).has_cards(Zone::Hand, 1),
        Player(P0).controls(ROPE, 1),
        Player(P1).controls(ROPE, 0),
        Player(P2).controls(ROPE, 0),
    ])];

/// Each player who controls more lands counts, not only one.
const MORE_LANDS: &[Scenario] = &[
    TABLE
        .titled("Oreskos Explorer finds a Plains for each player with more lands")
        .battlefield(P0, &[names::PLAINS; 3])
        .battlefield(P1, &[names::PLAINS; 2])
        .battlefield(P2, &[names::FOREST; 4])
        .hand(P1, &[EXPLORER])
        .library(P1, &[names::PLAINS, names::PLAINS, names::PLAINS])
        .actions(&[
            Player(P1).casts(EXPLORER),
            Resolve,
            Resolve,
            Player(P1).picks_up_to(names::PLAINS),
            Player(P1).picks_up_to(names::PLAINS),
            Player(P1).has_cards(Zone::Hand, 2),
        ]),
    // Ruling: with no such player you still search and shuffle, though you can find nothing.
    TABLE
        .titled("Oreskos Explorer shuffles the library even where no player has more lands")
        .interaction(&[names::COSIS_TRICKSTER])
        .battlefield(P1, &[names::PLAINS; 2])
        .battlefield(P0, &[names::COSIS_TRICKSTER])
        .hand(P1, &[EXPLORER, names::PLAINS])
        .library(P1, &[names::PLAINS, names::PLAINS, names::PLAINS])
        .actions(&[
            Player(P1).casts(EXPLORER),
            Resolve,
            Resolve,
            Resolve,
            Player(P0).yes(),
            Player(P0).pt(names::COSIS_TRICKSTER, 2, 2),
            Player(P1).has_cards(Zone::Hand, 1),
        ]),
];

/// One card for each player who controls one, and none for one who controls none.
const ORNAMENTS: &[Scenario] = &[TABLE
    .titled("Bonder's Ornament draws one card for each player who controls one, however many")
    .battlefield(
        P1,
        &[
            ORNAMENT,
            ORNAMENT,
            names::ISLAND,
            names::ISLAND,
            names::ISLAND,
            names::ISLAND,
        ],
    )
    .battlefield(P2, &[ORNAMENT])
    .actions(&[
        Player(P1).activates(ORNAMENT, 1),
        Resolve,
        Player(P0).has_cards(Zone::Hand, 0),
        Player(P1).has_cards(Zone::Hand, 1),
        Player(P2).has_cards(Zone::Hand, 1),
    ])];

/// Creatures of two owners go back together, and the controller's own stays.
const OWNERS: &[Scenario] = &[TABLE
    .titled("Homeward Path returns every creature to its owner at once")
    .interaction(&[names::REANIMATE])
    .battlefield(P1, &[PATH, names::SWAMP, names::SWAMP, names::ORNITHOPTER])
    .graveyard(P0, &[BEARS])
    .graveyard(P2, &[names::HILL_GIANT])
    .hand(P1, &[names::REANIMATE, names::REANIMATE])
    .actions(&[
        Player(P1).casts(names::REANIMATE),
        Player(P1).targets(BEARS),
        Resolve,
        Player(P1).casts(names::REANIMATE),
        Resolve,
        Player(P1).controls(BEARS, 1),
        Player(P1).controls(names::HILL_GIANT, 1),
        Player(P1).activates(PATH, 1),
        Resolve,
        Player(P0).controls(BEARS, 1),
        Player(P2).controls(names::HILL_GIANT, 1),
        Player(P1).controls(names::ORNITHOPTER, 1),
    ])];

/// This module's scenarios by the card that has the ability, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (AGLOW, MANA_JOINED),
    (SOWER, TWO_CHOSEN),
    (OFFERING, CHOSEN_TWICE),
    (ROPE, TO_THE_RIGHT),
    (ORACLE, ONE_HAND),
    (EXPLORER, MORE_LANDS),
    (ORNAMENT, ORNAMENTS),
    (PATH, OWNERS),
];
