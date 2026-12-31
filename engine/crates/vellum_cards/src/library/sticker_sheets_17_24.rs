//! The ability stickers of sticker sheets 17 to 24 (see [CR 123.1]), one scenario for each
//! sticker: Ticketomaton puts it on a creature, which then does what it says.
//!
//! [CR 123.1]: https://yawgatog.com/resources/magic-rules/#R1231

use vellum_card::{CounterKind, SheetId};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{Counters, ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const ROBOT: &str = names::TICKETOMATON;
const BEARS: &str = props::GREEN_CREATURE.card;
const ELVES: &str = names::LLANOWAR_ELVES;
const ELEMENTAL: &str = names::AIR_ELEMENTAL;
const MOUNTAIN: &str = names::MOUNTAIN;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const BOLT: &str = names::LIGHTNING_BOLT;
const UNSUMMON: &str = names::UNSUMMON;
/// The slots of a sheet's first and second ability stickers.
const FIRST: u8 = SheetId::FIRST_ABILITY;
const SECOND: u8 = SheetId::FIRST_ABILITY + 1;

/// Ticketomaton gives one ticket itself, so a sticker that costs one more than `n` is paid for.
const fn tickets(n: u8) -> Counters {
    Counters {
        kind: CounterKind::Ticket,
        count: n,
    }
}

const fn block(card: &'static str) -> Action {
    THEM.chooses(DecisionKind::Blocker, card)
}

const SHEET_17: &[SheetId] = &[SheetId::new(17)];
const SHEET_18: &[SheetId] = &[SheetId::new(18)];
const SHEET_19: &[SheetId] = &[SheetId::new(19)];
const SHEET_20: &[SheetId] = &[SheetId::new(20)];
const SHEET_21: &[SheetId] = &[SheetId::new(21)];
const SHEET_22: &[SheetId] = &[SheetId::new(22)];
const SHEET_23: &[SheetId] = &[SheetId::new(23)];
const SHEET_24: &[SheetId] = &[SheetId::new(24)];

pub const SHEETS_17_TO_24: &[Scenario] = &[
    Scenario::new("sheet 17: mentor puts a counter on a smaller attacker")
        .interaction(&[ELVES])
        .hand(P0, &[ROBOT])
        .battlefield(P0, &[BEARS, ELVES, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .player_counters(P0, &[tickets(1)])
        .sticker_sheets(P0, SHEET_17)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            ME.attacks_with(BEARS),
            ME.attacks_with(ELVES),
            Resolve,
            ME.counters(ELVES, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("sheet 17: leaving the battlefield may destroy a creature with power 4")
        .interaction(&[ELEMENTAL, UNSUMMON])
        .hand(P0, &[ROBOT, UNSUMMON])
        .battlefield(P0, &[BEARS, ISLAND, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[ELEMENTAL])
        .player_counters(P0, &[tickets(2)])
        .sticker_sheets(P0, SHEET_17)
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
            ME.yes(),
            THEM.has(Zone::Graveyard, ELEMENTAL, 1),
        ]),
    Scenario::new("sheet 18: attacking with the sticker gets a ticket")
        .hand(P0, &[ROBOT])
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .player_counters(P0, &[tickets(1)])
        .sticker_sheets(P0, SHEET_18)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            ME.player_counters(CounterKind::Ticket, 0),
            ME.attacks_with(BEARS),
            Resolve,
            ME.player_counters(CounterKind::Ticket, 1),
        ]),
    Scenario::new("sheet 18: undying returns the creature with a counter")
        .interaction(&[BOLT])
        .hand(P0, &[ROBOT, BOLT])
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .player_counters(P0, &[tickets(2)])
        .sticker_sheets(P0, SHEET_18)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            ME.controls(BEARS, 1),
            ME.counters(BEARS, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("sheet 19: combat damage to a player blinks a creature")
        .interaction(&[ELVES])
        .hand(P0, &[ROBOT])
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .permanents(
            P0,
            &[Permanent::new(ELVES).counters(CounterKind::PlusOne, 1)],
        )
        .player_counters(P0, &[tickets(1)])
        .sticker_sheets(P0, SHEET_19)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            ME.targets(ELVES),
            Resolve,
            ME.controls(ELVES, 1),
            ME.counters(ELVES, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("sheet 19: the creature taps to untap another permanent")
        .hand(P0, &[ROBOT])
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .permanents(P0, &[Permanent::new(ISLAND).tapped()])
        .player_counters(P0, &[tickets(2)])
        .sticker_sheets(P0, SHEET_19)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.activates_granted(BEARS, 0),
            ME.targets(ISLAND),
            Resolve,
            ME.tapped(ISLAND, 0),
            ME.tapped(BEARS, 1),
        ]),
    Scenario::new("sheet 20: trample deals the excess to the player")
        .interaction(&[ELVES])
        .hand(P0, &[ROBOT])
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[ELVES])
        .player_counters(P0, &[tickets(1)])
        .sticker_sheets(P0, SHEET_20)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            ME.attacks_with(BEARS),
            block(ELVES),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(19),
        ]),
    Scenario::new("sheet 20: monstrosity 3 puts three counters on the creature")
        .hand(P0, &[ROBOT])
        .battlefield(
            P0,
            &[
                BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .player_counters(P0, &[tickets(2)])
        .sticker_sheets(P0, SHEET_20)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.activates_granted(BEARS, 0),
            Resolve,
            ME.counters(BEARS, CounterKind::PlusOne, 3),
        ]),
    Scenario::new("sheet 21: outlast taps the creature for a counter")
        .hand(P0, &[ROBOT])
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .player_counters(P0, &[tickets(1)])
        .sticker_sheets(P0, SHEET_21)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            ME.activates_granted(BEARS, 0),
            Resolve,
            ME.counters(BEARS, CounterKind::PlusOne, 1),
            ME.tapped(BEARS, 1),
        ]),
    Scenario::new("sheet 21: dying gets seven tickets")
        .interaction(&[BOLT])
        .hand(P0, &[ROBOT, BOLT])
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .player_counters(P0, &[tickets(2)])
        .sticker_sheets(P0, SHEET_21)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            ME.player_counters(CounterKind::Ticket, 7),
        ]),
    Scenario::new("sheet 22: a noncreature spell triggers each prowess")
        .interaction(&[ELEMENTAL, BOLT])
        .hand(P0, &[ROBOT, BOLT])
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[ELEMENTAL])
        .player_counters(P0, &[tickets(1)])
        .sticker_sheets(P0, SHEET_22)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            ME.casts(BOLT),
            ME.targets(ELEMENTAL),
            ME.chooses(DecisionKind::TriggerOrder, BEARS),
            stack(3),
            Resolve,
            Resolve,
            Resolve,
            ME.pt(BEARS, 4, 4),
        ]),
    Scenario::new("sheet 22: the creature deals 2 damage to a target")
        .interaction(&[ELVES])
        .hand(P0, &[ROBOT])
        .battlefield(
            P0,
            &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .battlefield(P1, &[ELVES])
        .player_counters(P0, &[tickets(4)])
        .sticker_sheets(P0, SHEET_22)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.activates_granted(BEARS, 0),
            ME.targets(ELVES),
            Resolve,
            THEM.has(Zone::Graveyard, ELVES, 1),
            ME.tapped(BEARS, 1),
        ]),
    Scenario::new("sheet 23: a block costs the defending player 2 life")
        .interaction(&[ELVES])
        .hand(P0, &[ROBOT])
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[ELVES])
        .player_counters(P0, &[tickets(1)])
        .sticker_sheets(P0, SHEET_23)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            ME.attacks_with(BEARS),
            block(ELVES),
            Resolve,
            THEM.life(18),
        ]),
    Scenario::new("sheet 23: a creature without flying cannot block")
        .interaction(&[ELVES])
        .hand(P0, &[ROBOT])
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[ELVES])
        .player_counters(P0, &[tickets(2)])
        .sticker_sheets(P0, SHEET_23)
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
    Scenario::new("sheet 24: attacking untaps a permanent")
        .hand(P0, &[ROBOT])
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .permanents(P0, &[Permanent::new(ISLAND).tapped()])
        .player_counters(P0, &[tickets(1)])
        .sticker_sheets(P0, SHEET_24)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            ME.attacks_with(BEARS),
            ME.targets(ISLAND),
            Resolve,
            ME.tapped(ISLAND, 0),
        ]),
    Scenario::new("sheet 24: a creature entering pumps the team")
        .interaction(&[ELVES])
        .hand(P0, &[ROBOT, ELVES])
        .battlefield(P0, &[BEARS, FOREST, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .player_counters(P0, &[tickets(3)])
        .sticker_sheets(P0, SHEET_24)
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.casts(ELVES),
            Resolve,
            Resolve,
            ME.pt(BEARS, 3, 3),
            ME.pt(ELVES, 2, 2),
        ]),
];

pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[(ROBOT, SHEETS_17_TO_24)];
