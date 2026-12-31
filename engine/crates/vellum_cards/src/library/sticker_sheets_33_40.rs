//! The ability stickers of sheets 33 to 40 (see [CR 123.7]): each gives its ability to the
//! creature it is put on.
//!
//! [CR 123.7]: https://yawgatog.com/resources/magic-rules/#R1237

use vellum_card::{CounterKind, SheetId};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Counters, ME, Resolve, THEM, advance_to};

use crate::{names, props, tokens};

const ROBOT: &str = names::TICKETOMATON;
const BEARS: &str = props::GREEN_CREATURE.card;
const GIANT: &str = names::HILL_GIANT;
const LIONS: &str = names::SAVANNAH_LIONS;
const WAGG: &str = names::ALMIGHTY_BRUSHWAGG;
const BRUSHWAGG: &str = names::BRUSHWAGG;
const GROWTH: &str = names::GIANT_GROWTH;
const MURDER: &str = names::MURDER;
const UNSUMMON: &str = names::UNSUMMON;
const SPLITTER: &str = names::BONESPLITTER;
const RING: &str = names::SOL_RING;
const MOUNTAIN: &str = names::MOUNTAIN;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const FOREST: &str = names::FOREST;
/// The places of a sheet's two ability stickers.
const FIRST: u8 = SheetId::FIRST_ABILITY;
const SECOND: u8 = SheetId::FIRST_ABILITY + 1;
/// More tickets than any sticker costs.
const TICKETS: &[Counters] = &[Counters {
    kind: CounterKind::Ticket,
    count: 6,
}];
const MOUNTAINS: &[&str] = &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN];
/// Lands for Ticketomaton and then a black or a green spell.
const MIXED: &[&str] = &[
    BEARS, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN, FOREST,
];
const ISLANDS: &[&str] = &[BEARS, ISLAND, ISLAND, ISLAND, ISLAND];

const SHEET_33: &[SheetId] = &[SheetId::new(33)];
const SHEET_34: &[SheetId] = &[SheetId::new(34)];
const SHEET_35: &[SheetId] = &[SheetId::new(35)];
const SHEET_36: &[SheetId] = &[SheetId::new(36)];
const SHEET_37: &[SheetId] = &[SheetId::new(37)];
const SHEET_38: &[SheetId] = &[SheetId::new(38)];
const SHEET_39: &[SheetId] = &[SheetId::new(39)];
const SHEET_40: &[SheetId] = &[SheetId::new(40)];

/// The cards these scenarios are about.
pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[(ROBOT, ABILITIES)];

pub const ABILITIES: &[Scenario] = &[
    Scenario::new("sheet 33: the first sticker pumps power and shrinks toughness")
        .hand(P0, &[ROBOT])
        .battlefield(P0, MOUNTAINS)
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_33)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            ME.activates_granted(BEARS, 0),
            Resolve,
            ME.pt(BEARS, 3, 1),
        ]),
    Scenario::new("sheet 33: a dying creature gives counters for its last known power")
        .hand(P0, &[ROBOT, GROWTH, MURDER])
        .battlefield(P0, MIXED)
        .battlefield(P1, &[GIANT])
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_33)
        .interaction(&[GROWTH, MURDER])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.casts(GROWTH),
            ME.targets(BEARS),
            Resolve,
            ME.casts(MURDER),
            ME.targets(BEARS),
            Resolve,
            ME.targets(ROBOT),
            Resolve,
            ME.yes(),
            ME.pt(ROBOT, 7, 7),
        ]),
    Scenario::new("sheet 34: an attack creates a Treasure")
        .hand(P0, &[ROBOT])
        .battlefield(P0, MOUNTAINS)
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_34)
        .interaction(&[tokens::TREASURE_TOKEN])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            ME.attacks_with(BEARS),
            Resolve,
            ME.has(Zone::Battlefield, tokens::TREASURE_TOKEN, 1),
        ]),
    Scenario::new("sheet 34: a creature given flying is past a blocker on the ground")
        .hand(P0, &[ROBOT])
        .battlefield(
            P0,
            &[
                BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .battlefield(P1, &[GIANT])
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_34)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.activates_granted(BEARS, 0),
            ME.targets(BEARS),
            Resolve,
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(18),
        ]),
    Scenario::new("sheet 35: a creature that leaves makes a player discard")
        .hand(P0, &[ROBOT, UNSUMMON])
        .battlefield(P0, ISLANDS)
        .hand(P1, &[GROWTH])
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_35)
        .interaction(&[GROWTH, UNSUMMON])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            ME.casts(UNSUMMON),
            ME.targets(BEARS),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            THEM.has(Zone::Graveyard, GROWTH, 1),
        ]),
    Scenario::new("sheet 35: a creature that leaves leaves five Clown Robots behind")
        .hand(P0, &[ROBOT, UNSUMMON])
        .battlefield(P0, ISLANDS)
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_35)
        .interaction(&["Clown Robot Token", UNSUMMON])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.casts(UNSUMMON),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            ME.has(Zone::Battlefield, "Clown Robot Token", 5),
        ]),
    Scenario::new("sheet 36: a dying creature returns a noncreature, nonland card")
        .hand(P0, &[ROBOT, MURDER])
        .battlefield(P0, MIXED)
        .graveyard(P0, &[GROWTH, ISLAND, GIANT])
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_36)
        .interaction(&[GROWTH, MURDER])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            ME.casts(MURDER),
            ME.targets(BEARS),
            Resolve,
            ME.targets(GROWTH),
            Resolve,
            ME.has(Zone::Hand, GROWTH, 1),
        ]),
    Scenario::new("sheet 36: combat damage mills twice as many cards")
        .hand(P0, &[ROBOT])
        .battlefield(P0, MOUNTAINS)
        .library(P1, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_36)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.has(Zone::Graveyard, ISLAND, 4),
        ]),
    Scenario::new("sheet 37: ward counters a spell its controller does not pay for")
        .hand(P0, &[ROBOT])
        .battlefield(P0, MOUNTAINS)
        .hand(P1, &[MURDER])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_37)
        .interaction(&[MURDER])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            THEM.casts(MURDER),
            THEM.targets(BEARS),
            THEM.has(Zone::Graveyard, MURDER, 1),
            ME.has(Zone::Battlefield, BEARS, 1),
        ]),
    Scenario::new("sheet 37: provoke makes its target block")
        .hand(P0, &[ROBOT])
        .battlefield(P0, MOUNTAINS)
        .battlefield(P1, &[GIANT])
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_37)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.attacks_with(BEARS),
            Resolve,
            ME.yes(),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(20),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("sheet 38: the creature taps for mana of another color")
        .hand(P0, &[ROBOT, GROWTH])
        .battlefield(P0, MOUNTAINS)
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_38)
        .interaction(&[GROWTH])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            ME.casts(GROWTH),
            ME.targets(BEARS),
            Resolve,
            ME.tapped(BEARS, 1),
            ME.pt(BEARS, 5, 5),
        ]),
    Scenario::new("sheet 38: an attacker gets power for each word of its type line")
        .hand(P0, &[ROBOT])
        .battlefield(P0, MOUNTAINS)
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_38)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.attacks_with(BEARS),
            Resolve,
            ME.pt(BEARS, 4, 2),
        ]),
    Scenario::new("sheet 38: a Brushwagg gets nothing")
        .hand(P0, &[ROBOT])
        .battlefield(P0, &[WAGG, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_38)
        .interaction(&[WAGG])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(WAGG),
            ME.puts_sticker(0, SECOND),
            ME.attacks_with(WAGG),
            ME.pt(WAGG, 1, 1),
        ]),
    Scenario::new("sheet 39: the creature taps to gain life")
        .hand(P0, &[ROBOT])
        .battlefield(P0, MOUNTAINS)
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_39)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            ME.activates_granted(BEARS, 0),
            Resolve,
            ME.life(21),
        ]),
    Scenario::new("sheet 39: an attack taps opposing creatures of equal power or toughness")
        .hand(P0, &[ROBOT])
        .battlefield(P0, MOUNTAINS)
        .battlefield(P1, &[BEARS, LIONS, BRUSHWAGG, GIANT])
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_39)
        .interaction(&[BRUSHWAGG])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.attacks_with(BEARS),
            Resolve,
            THEM.tapped(BEARS, 1),
            THEM.tapped(LIONS, 1),
            THEM.tapped(BRUSHWAGG, 1),
            THEM.tapped(GIANT, 0),
        ]),
    Scenario::new("sheet 40: an attack puts a counter on the creature")
        .hand(P0, &[ROBOT])
        .battlefield(P0, MOUNTAINS)
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_40)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            ME.attacks_with(BEARS),
            Resolve,
            ME.pt(BEARS, 3, 3),
        ]),
    Scenario::new("sheet 40: a third artifact gives protection, which unattaches Equipment")
        .hand(P0, &[ROBOT, RING])
        .battlefield(
            P0,
            &[
                BEARS, SPLITTER, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_40)
        .interaction(&[SPLITTER, RING])
        .actions(&[
            ME.activates(SPLITTER, 1),
            Resolve,
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.pt(BEARS, 4, 2),
            ME.casts(RING),
            Resolve,
            ME.pt(BEARS, 2, 2),
        ]),
];
