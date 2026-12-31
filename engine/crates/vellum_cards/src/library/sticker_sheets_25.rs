//! The abilities of sticker sheets 25 to 32 ([CR 123.7](https://yawgatog.com/resources/magic-rules/#R1237)):
//! each is put by Ticketomaton on the Bears, or another permanent, and then used.

use vellum_card::{CounterKind, SheetId, Subtype};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Pick, Scenario};
use vellum_scenario_types::{Counters, ME, Resolve, THEM, advance_to, stack};

use crate::names;

const ROBOT: &str = names::TICKETOMATON;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
/// Its mana value is 1.
const LIONS: &str = names::SAVANNAH_LIONS;
const SHOCK: &str = names::SHOCK;
const RING: &str = names::SOL_RING;
const DISENCHANT: &str = names::DISENCHANT;
const BOBBLEHEAD: &str = names::LUCK_BOBBLEHEAD;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const FOOD: &str = "Food Token";
const TREASURE: &str = "Treasure Token";

/// The places of a sheet's two ability stickers.
const FIRST: u8 = SheetId::FIRST_ABILITY;
const SECOND: u8 = SheetId::FIRST_ABILITY + 1;

const fn tickets(count: u8) -> Counters {
    Counters {
        kind: CounterKind::Ticket,
        count,
    }
}

/// Ticketomaton is cast, its player puts the ability in `$slot` of their sheet on `$on`, and
/// then the actions that follow happen.
macro_rules! stickered {
    ($on:expr, $slot:expr; $($action:expr),* $(,)?) => {
        &[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to($on),
            ME.puts_sticker(0, $slot),
            $($action),*
        ]
    };
}

/// A player with one sheet and, beside the ticket Ticketomaton gives, `before` tickets.
const fn with_sheet(
    title: &'static str,
    sheet: &'static [SheetId],
    before: &'static [Counters],
) -> Scenario {
    Scenario::new(title)
        .hand(P0, &[ROBOT])
        .battlefield(
            P0,
            &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4])
        .player_counters(P0, before)
        .sticker_sheets(P0, sheet)
}

const SHEET_25: &[SheetId] = &[SheetId::new(25)];
const SHEET_26: &[SheetId] = &[SheetId::new(26)];
const SHEET_27: &[SheetId] = &[SheetId::new(27)];
const SHEET_28: &[SheetId] = &[SheetId::new(28)];
const SHEET_29: &[SheetId] = &[SheetId::new(29)];
const SHEET_30: &[SheetId] = &[SheetId::new(30)];
const SHEET_31: &[SheetId] = &[SheetId::new(31)];
const SHEET_32: &[SheetId] = &[SheetId::new(32)];

pub const SHEET_ABILITIES: &[Scenario] = &[
    with_sheet(
        "sheet 25: a permanent that leaves makes two Food",
        SHEET_25,
        &[tickets(1)],
    )
    .interaction(&[SHOCK, FOOD])
    .hand(P0, &[ROBOT, SHOCK])
    .actions(stickered![BEARS, FIRST;
        ME.casts(SHOCK),
        ME.targets(BEARS),
        Resolve,
        Resolve,
        ME.controls(FOOD, 2),
    ]),
    with_sheet(
        "sheet 25: a creature that dies destroys a nonland permanent",
        SHEET_25,
        &[tickets(3)],
    )
    .interaction(&[GIANT, SHOCK])
    .hand(P0, &[ROBOT, SHOCK])
    .battlefield(P1, &[GIANT])
    .actions(stickered![BEARS, SECOND;
        ME.casts(SHOCK),
        ME.targets(BEARS),
        Resolve,
        ME.targets(GIANT),
        Resolve,
        THEM.has(Zone::Graveyard, GIANT, 1),
    ]),
    with_sheet(
        "sheet 25: an artifact that is destroyed dies too",
        SHEET_25,
        &[tickets(3)],
    )
    .interaction(&[GIANT, RING, DISENCHANT])
    .hand(P0, &[ROBOT, DISENCHANT])
    .battlefield(P0, &[RING, PLAINS, PLAINS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
    .battlefield(P1, &[GIANT])
    .actions(stickered![RING, SECOND;
        ME.casts(DISENCHANT),
        ME.targets(RING),
        Resolve,
        ME.targets(GIANT),
            Resolve,
            THEM.has(Zone::Graveyard, GIANT, 1),
    ]),
    with_sheet(
        "sheet 26: a creature gains all creature types until end of turn",
        SHEET_26,
        &[tickets(1)],
    )
    .actions(stickered![BEARS, FIRST;
        ME.activates_granted(BEARS, 0),
        ME.targets(BEARS),
        Resolve,
        ME.has_subtype(BEARS, Subtype::Goblin, true),
        ME.passes(),
            ME.passes(),
        ME.done_attacking(),
        advance_to(2, TurnStep::PrecombatMain),
        ME.has_subtype(BEARS, Subtype::Goblin, false),
    ]),
    with_sheet(
        "sheet 26: casting an instant draws a card",
        SHEET_26,
        &[tickets(2)],
    )
    .interaction(&[SHOCK])
    .hand(P0, &[ROBOT, SHOCK])
    .actions(stickered![BEARS, SECOND;
        ME.casts(SHOCK),
        ME.targets_player(THEM),
        Resolve,
        ME.has(Zone::Hand, ISLAND, 1),
        Resolve,
        THEM.life(18),
    ]),
    with_sheet(
        "sheet 27: the next roll gets a die that is ignored",
        SHEET_27,
        &[tickets(1)],
    )
    .interaction(&[BOBBLEHEAD, TREASURE])
    .battlefield(
        P0,
        &[BEARS, BOBBLEHEAD, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
    )
    .rolls(&[2, 5])
    .actions(stickered![BEARS, FIRST;
        ME.activates_granted(BEARS, 0),
        ME.targets_player(ME),
        Resolve,
        ME.activates(BOBBLEHEAD, 1),
        Resolve,
        ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
            // The 5 is left, which is odd.
            ME.controls(TREASURE, 0),
    ]),
    with_sheet(
        "sheet 27: a creature with an odd mana value can't block it",
        SHEET_27,
        &[tickets(2)],
    )
    .interaction(&[LIONS])
    .battlefield(P1, &[LIONS])
    .actions(stickered![BEARS, SECOND;
        ME.attacks_with(BEARS),
        advance_to(1, TurnStep::PostcombatMain),
        THEM.life(18),
    ]),
    with_sheet(
        "sheet 28: a permanent that leaves draws a card",
        SHEET_28,
        &[tickets(1)],
    )
    .interaction(&[SHOCK])
    .hand(P0, &[ROBOT, SHOCK])
    .actions(stickered![BEARS, FIRST;
        ME.casts(SHOCK),
        ME.targets(BEARS),
        Resolve,
        Resolve,
        ME.has(Zone::Hand, ISLAND, 1),
    ]),
    with_sheet(
        "sheet 28: a creature entering makes it a 13/13 Eldrazi for the turn",
        SHEET_28,
        &[tickets(4)],
    )
    .interaction(&[LIONS])
    .hand(P0, &[ROBOT, LIONS])
    .battlefield(P0, &[BEARS, PLAINS, MOUNTAIN, MOUNTAIN, MOUNTAIN, PLAINS])
    .actions(stickered![BEARS, SECOND;
        ME.casts(LIONS),
        Resolve,
        Resolve,
        ME.pt(BEARS, 13, 13),
        ME.has_subtype(BEARS, Subtype::Eldrazi, true),
        ME.has_subtype(BEARS, Subtype::Bear, true),
        ME.passes(),
        ME.done_attacking(),
        advance_to(2, TurnStep::PrecombatMain),
        ME.pt(BEARS, 2, 2),
    ]),
    with_sheet(
        "sheet 29: a creature with greater power can't block it",
        SHEET_29,
        &[tickets(1)],
    )
    .interaction(&[GIANT])
    .battlefield(P1, &[GIANT])
    .actions(stickered![BEARS, FIRST;
        ME.attacks_with(BEARS),
        advance_to(1, TurnStep::PostcombatMain),
        THEM.life(18),
    ]),
    with_sheet(
        "sheet 29: battle cry raises the other attacker",
        SHEET_29,
        &[tickets(2)],
    )
    .interaction(&[GIANT])
    .battlefield(P0, &[BEARS, GIANT, MOUNTAIN, MOUNTAIN, MOUNTAIN])
    .actions(stickered![BEARS, SECOND;
        ME.attacks_with(BEARS),
        ME.attacks_with(GIANT),
        Resolve,
        ME.pt(GIANT, 4, 3),
        ME.pt(BEARS, 2, 2),
    ]),
    with_sheet(
        "sheet 30: it draws a card and then discards one",
        SHEET_30,
        &[tickets(1)],
    )
    .interaction(&[SHOCK])
    .hand(P0, &[ROBOT, SHOCK])
    .actions(stickered![BEARS, FIRST;
        ME.activates_granted(BEARS, 0),
        Resolve,
        ME.chooses(DecisionKind::ChooseObject, ISLAND),
        ME.has(Zone::Graveyard, ISLAND, 1),
        ME.has(Zone::Hand, SHOCK, 1),
    ]),
    with_sheet(
        "sheet 30: attacking gains 3 life and draws",
        SHEET_30,
        &[tickets(3)],
    )
    .actions(stickered![BEARS, SECOND;
        ME.attacks_with(BEARS),
        Resolve,
        ME.life(23),
        ME.has(Zone::Hand, ISLAND, 1),
    ]),
    with_sheet(
        "sheet 31: the target creature can't block it",
        SHEET_31,
        &[tickets(1)],
    )
    .interaction(&[GIANT])
    .battlefield(P1, &[GIANT])
    .actions(stickered![BEARS, FIRST;
        ME.activates_granted(BEARS, 0),
        ME.targets(GIANT),
        Resolve,
        ME.passes(),
        ME.passes(),
        ME.attacks_with(BEARS),
        advance_to(1, TurnStep::PostcombatMain),
        THEM.life(18),
    ]),
    with_sheet(
        "sheet 31: at an end step after a death it shrinks and draws",
        SHEET_31,
        &[tickets(3)],
    )
    .interaction(&[LIONS, SHOCK])
    .hand(P0, &[ROBOT, SHOCK])
    .battlefield(P1, &[LIONS])
    .actions(stickered![BEARS, SECOND;
        ME.casts(SHOCK),
        ME.targets(LIONS),
        Resolve,
        ME.passes(),
        ME.done_attacking(),
        advance_to(1, TurnStep::End),
        Resolve,
        ME.pt(BEARS, 1, 1),
        ME.has(Zone::Hand, ISLAND, 1),
    ]),
    with_sheet(
        "sheet 31: with no death the end step does nothing",
        SHEET_31,
        &[tickets(3)],
    )
    .actions(stickered![BEARS, SECOND;

        ME.done_attacking(),
        advance_to(1, TurnStep::End),
        stack(0),
        ME.pt(BEARS, 2, 2),
    ]),
    with_sheet(
        "sheet 32: it gets +2/+0 until end of turn",
        SHEET_32,
        &[tickets(1)],
    )
    .actions(stickered![BEARS, FIRST;
        ME.activates_granted(BEARS, 0),
        Resolve,
        ME.pt(BEARS, 4, 2),
        ME.passes(),
        ME.done_attacking(),
        advance_to(2, TurnStep::PrecombatMain),
        ME.pt(BEARS, 2, 2),
    ]),
    with_sheet(
        "sheet 32: a creature entering deals 2 damage to a player",
        SHEET_32,
        &[tickets(3)],
    )
    .interaction(&[LIONS])
    .hand(P0, &[ROBOT, LIONS])
    .battlefield(P0, &[BEARS, PLAINS, MOUNTAIN, MOUNTAIN, MOUNTAIN, PLAINS])
    .actions(stickered![BEARS, SECOND;
        ME.casts(LIONS),
        Resolve,
        ME.targets_player(THEM),
        Resolve,
        THEM.life(18),
    ]),
];

/// The card these scenarios are about.
pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[(ROBOT, SHEET_ABILITIES)];
