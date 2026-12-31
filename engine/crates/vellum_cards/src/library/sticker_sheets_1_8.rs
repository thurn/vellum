//! The ability stickers of sheets 1 to 8 (see [CR 123.7]) that the sticker scenarios do not
//! already play: each gives its ability to the creature it is put on.
//!
//! [CR 123.7]: https://yawgatog.com/resources/magic-rules/#R1237

use vellum_card::{CounterKind, SheetId};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Counters, ME, Permanent, Resolve, THEM, advance_to};

use crate::{names, props};

const ROBOT: &str = names::TICKETOMATON;
const BEARS: &str = props::GREEN_CREATURE.card;
const GIANT: &str = names::HILL_GIANT;
const LIONS: &str = names::SAVANNAH_LIONS;
const MURDER: &str = names::MURDER;
const RING: &str = names::SOL_RING;
/// A noncreature spell that one Mountain cannot pay for.
const MINE: &str = names::HOWLING_MINE;
const MOUNTAIN: &str = names::MOUNTAIN;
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
/// Lands for Ticketomaton and then a black spell.
const MIXED: &[&str] = &[
    BEARS, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN, FOREST,
];

const SHEET_1: &[SheetId] = &[SheetId::new(1)];
const SHEET_2: &[SheetId] = &[SheetId::new(2)];
const SHEET_3: &[SheetId] = &[SheetId::new(3)];
const SHEET_4: &[SheetId] = &[SheetId::new(4)];
const SHEET_5: &[SheetId] = &[SheetId::new(5)];
const SHEET_6: &[SheetId] = &[SheetId::new(6)];
const SHEET_7: &[SheetId] = &[SheetId::new(7)];
const SHEET_8: &[SheetId] = &[SheetId::new(8)];

/// The cards these scenarios are about.
pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[(ROBOT, ABILITIES)];

pub const ABILITIES: &[Scenario] = &[
    Scenario::new("sheet 1: a creature given haste attacks the turn it enters")
        .hand(P0, &[ROBOT])
        .battlefield(P0, MOUNTAINS)
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_1)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(ROBOT),
            ME.puts_sticker(0, FIRST),
            ME.attacks_with(ROBOT),
            ME.done_attacking(),
            ME.tapped(ROBOT, 1),
        ]),
    Scenario::new("sheet 2: a deathtouch creature kills a bigger blocker")
        .hand(P0, &[ROBOT])
        .battlefield(P0, MOUNTAINS)
        .battlefield(P1, &[GIANT])
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_2)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            ME.attacks_with(BEARS),
            THEM.chooses(DecisionKind::Blocker, GIANT),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.has(Zone::Graveyard, GIANT, 1),
        ]),
    Scenario::new("sheet 2: combat damage creates that many Squirrels")
        .hand(P0, &[ROBOT])
        .battlefield(P0, MOUNTAINS)
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_2)
        .interaction(&["Squirrel Token"])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::EndOfCombat),
            ME.has(Zone::Battlefield, "Squirrel Token", 2),
        ]),
    Scenario::new("sheet 3: a creature with menace is not blocked by one creature")
        .hand(P0, &[ROBOT])
        .battlefield(P0, MOUNTAINS)
        .battlefield(P1, &[GIANT])
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_3)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(18),
        ]),
    Scenario::new("sheet 3: a creature with persist returns with a -1/-1 counter")
        .hand(P0, &[ROBOT, MURDER])
        .battlefield(P0, MIXED)
        .interaction(&[MURDER])
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_3)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.casts(MURDER),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            ME.pt(BEARS, 1, 1),
            ME.counters(BEARS, CounterKind::MinusOne, 1),
        ]),
    Scenario::new("sheet 4: an attacker with shadow is not blocked by an ordinary creature")
        .hand(P0, &[ROBOT])
        .battlefield(P0, MOUNTAINS)
        .battlefield(P1, &[GIANT])
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_4)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(18),
        ]),
    Scenario::new("sheet 5: a spell pumps by the generic mana in its cost")
        .hand(P0, &[ROBOT, RING])
        .battlefield(
            P0,
            &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .interaction(&[RING])
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_5)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            ME.casts(RING),
            Resolve,
            ME.pt(BEARS, 3, 3),
        ]),
    Scenario::new("sheet 5: an opponent cannot target a creature given hexproof")
        .hand(P0, &[ROBOT])
        .battlefield(P0, MOUNTAINS)
        .hand(P1, &[MURDER])
        .battlefield(P1, &[GIANT, SWAMP, SWAMP, SWAMP])
        .interaction(&[MURDER])
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_5)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            THEM.casts(MURDER),
            THEM.deciding(DecisionKind::Target, 2),
            THEM.targets(GIANT),
            THEM.has(Zone::Graveyard, GIANT, 1),
            ME.has(Zone::Battlefield, BEARS, 1),
        ]),
    Scenario::new("sheet 6: a creature with first strike survives its blocker")
        .hand(P0, &[ROBOT])
        .battlefield(P0, MOUNTAINS)
        .battlefield(P1, &[LIONS])
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_6)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            ME.attacks_with(BEARS),
            THEM.chooses(DecisionKind::Blocker, LIONS),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.has(Zone::Graveyard, LIONS, 1),
            ME.has(Zone::Battlefield, BEARS, 1),
        ]),
    Scenario::new("sheet 6: combat damage draws that many cards")
        .hand(P0, &[ROBOT])
        .battlefield(P0, MOUNTAINS)
        .library(P0, &[FOREST, FOREST, FOREST])
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_6)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::EndOfCombat),
            ME.has_cards(Zone::Hand, 2),
            THEM.life(18),
        ]),
    Scenario::new("sheet 7: a creature is sacrificed to draw two cards")
        .hand(P0, &[ROBOT])
        .battlefield(P0, MOUNTAINS)
        .library(P0, &[FOREST, FOREST, FOREST])
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_7)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            ME.activates_granted(BEARS, 0),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has_cards(Zone::Hand, 2),
        ]),
    Scenario::new("sheet 7: an attack proliferates")
        .hand(P0, &[ROBOT])
        .permanents(
            P0,
            &[
                Permanent::new(BEARS),
                Permanent::new(GIANT).counters(CounterKind::PlusOne, 1),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
            ],
        )
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_7)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            Resolve,
            ME.picks_up_to(GIANT),
            ME.done_picking(),
            ME.counters(GIANT, CounterKind::PlusOne, 2),
        ]),
    Scenario::new("sheet 8: a creature taps for two colorless mana for a noncreature spell")
        .hand(P0, &[ROBOT, MINE])
        .battlefield(P0, MOUNTAINS)
        .interaction(&[MINE])
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_8)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            ME.casts(MINE),
            Resolve,
            ME.has(Zone::Battlefield, MINE, 1),
            ME.tapped(BEARS, 1),
        ]),
    Scenario::new("sheet 8: a creature with infect gives poison counters")
        .hand(P0, &[ROBOT])
        .battlefield(P0, MOUNTAINS)
        .player_counters(P0, TICKETS)
        .sticker_sheets(P0, SHEET_8)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.player_counters(CounterKind::Poison, 2),
            THEM.life(20),
        ]),
];
