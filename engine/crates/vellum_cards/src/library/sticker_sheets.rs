//! The ability stickers of sheets 41 to 48: each is put on a creature, which then has the ability.

use vellum_card::{CounterKind, SheetId};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Counters, ME, Pick, Resolve, THEM, advance_to};

use crate::{names, props};

const ROBOT: &str = names::TICKETOMATON;
const BEARS: &str = props::GREEN_CREATURE.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const FLIER: &str = props::FLIER.card;
const RELIC: &str = props::ARTIFACT.card;
const WARRIOR: &str = names::STAUNCH_HEARTED_WARRIOR;
const RAIDER: &str = names::RAGING_GOBLIN;
const SLINGER: &str = names::GOBLIN_PIKER;
const BOLT: &str = names::LIGHTNING_BOLT;
const MOUNTAIN: &str = names::MOUNTAIN;

const FIRST: u8 = SheetId::FIRST_ABILITY;
const SECOND: u8 = SheetId::FIRST_ABILITY + 1;

const fn tickets(count: u8) -> Counters {
    Counters {
        kind: CounterKind::Ticket,
        count,
    }
}

pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[(ROBOT, ABILITIES)];

pub const ABILITIES: &[Scenario] = &[
    Scenario::new("sheet 41's {5} ability gives its player's creatures +1/+1")
        .hand(P0, &[ROBOT])
        .battlefield(
            P0,
            &[
                BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .battlefield(P1, &[BEARS])
        .player_counters(P0, &[tickets(1)])
        .sticker_sheets(P0, &[SheetId::new(41)])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            ME.player_counters(CounterKind::Ticket, 0),
            ME.activates_granted(BEARS, 0),
            Resolve,
            ME.pt(BEARS, 3, 3),
            ME.pt(ROBOT, 3, 3),
            THEM.pt(BEARS, 2, 2),
        ]),
    Scenario::new("sheet 41's protection prevents damage from a Human Warrior")
        .interaction(&[WARRIOR])
        .hand(P0, &[ROBOT])
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[WARRIOR])
        .player_counters(P0, &[tickets(2)])
        .sticker_sheets(P0, &[SheetId::new(41)])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.player_counters(CounterKind::Ticket, 0),
            ME.done_attacking(),
            THEM.passes(),
            THEM.attacks_with(WARRIOR),
            ME.chooses(DecisionKind::Blocker, BEARS),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(2, TurnStep::EndOfCombat),
            THEM.has(Zone::Graveyard, WARRIOR, 1),
            ME.has(Zone::Battlefield, BEARS, 1),
        ]),
    Scenario::new("sheet 42's heroic ability puts two counters on a creature its player targets")
        .interaction(&[BOLT])
        .hand(P0, &[ROBOT, BOLT])
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .player_counters(P0, &[tickets(1)])
        .sticker_sheets(P0, &[SheetId::new(42)])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            ME.player_counters(CounterKind::Ticket, 0),
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            ME.pt(BEARS, 4, 4),
            Resolve,
            ME.has(Zone::Battlefield, BEARS, 1),
        ]),
    Scenario::new("sheet 42's protection prevents damage from a creature of mana value 4")
        .interaction(&[WARRIOR])
        .hand(P0, &[ROBOT])
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[WARRIOR])
        .player_counters(P0, &[tickets(2)])
        .sticker_sheets(P0, &[SheetId::new(42)])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.player_counters(CounterKind::Ticket, 0),
            ME.done_attacking(),
            THEM.passes(),
            THEM.attacks_with(WARRIOR),
            ME.chooses(DecisionKind::Blocker, BEARS),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(2, TurnStep::EndOfCombat),
            THEM.has(Zone::Graveyard, WARRIOR, 1),
            ME.has(Zone::Battlefield, BEARS, 1),
        ]),
    Scenario::new("sheet 43's hellbent ability counts an empty hand")
        .hand(P0, &[ROBOT])
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .player_counters(P0, &[tickets(1)])
        .sticker_sheets(P0, &[SheetId::new(43)])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            ME.player_counters(CounterKind::Ticket, 0),
            ME.pt(BEARS, 5, 5),
        ]),
    Scenario::new("sheet 43's ability divides the sacrificed creature's power among two creatures")
        .interaction(&[RAIDER, SLINGER])
        .hand(P0, &[ROBOT])
        .battlefield(
            P0,
            &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .battlefield(P1, &[RAIDER, SLINGER])
        .player_counters(P0, &[tickets(3)])
        .sticker_sheets(P0, &[SheetId::new(43)])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.player_counters(CounterKind::Ticket, 0),
            ME.activates_granted(BEARS, 0),
            ME.target_count(2),
            ME.targets(RAIDER),
            ME.targets(SLINGER),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.has(Zone::Graveyard, RAIDER, 1),
            THEM.has(Zone::Graveyard, SLINGER, 1),
        ]),
    Scenario::new("sheet 44's creature exiles a card from a graveyard")
        .hand(P0, &[ROBOT])
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .graveyard(P0, &[THOPTER])
        .player_counters(P0, &[tickets(1)])
        .sticker_sheets(P0, &[SheetId::new(44)])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            ME.player_counters(CounterKind::Ticket, 0),
            ME.activates_granted(BEARS, 0),
            Resolve,
            ME.has(Zone::Exile, THOPTER, 1),
        ]),
    Scenario::new("sheet 44's threshold ability counts seven cards in a graveyard")
        .hand(P0, &[ROBOT])
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .graveyard(
            P0,
            &[
                MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .player_counters(P0, &[tickets(2)])
        .sticker_sheets(P0, &[SheetId::new(44)])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.player_counters(CounterKind::Ticket, 0),
            ME.pt(BEARS, 6, 2),
        ]),
    Scenario::new("sheet 45's mana helps to cast a creature spell")
        .hand(P0, &[ROBOT, ROBOT])
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .player_counters(P0, &[tickets(1)])
        .sticker_sheets(P0, &[SheetId::new(45)])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            ME.player_counters(CounterKind::Ticket, 0),
            ME.casts(ROBOT),
            ME.tapped(BEARS, 1),
            Resolve,
            ME.controls(ROBOT, 2),
        ]),
    Scenario::new("sheet 45 animates a noncreature artifact as combat begins")
        .hand(P0, &[ROBOT])
        .battlefield(P0, &[BEARS, RELIC, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .player_counters(P0, &[tickets(3)])
        .sticker_sheets(P0, &[SheetId::new(45)])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.player_counters(CounterKind::Ticket, 0),
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            ME.creature(RELIC, true),
            ME.pt(RELIC, 4, 4),
        ]),
    Scenario::new("sheet 46's creature is exiled to cast a card from the graveyard")
        .hand(P0, &[ROBOT])
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .graveyard(P0, &[THOPTER])
        .player_counters(P0, &[tickets(1)])
        .sticker_sheets(P0, &[SheetId::new(46)])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            ME.player_counters(CounterKind::Ticket, 0),
            ME.activates_granted(BEARS, 0),
            Resolve,
            ME.has(Zone::Exile, BEARS, 1),
            ME.casts(THOPTER),
            Resolve,
            ME.controls(THOPTER, 1),
        ]),
    Scenario::new("sheet 46 drains the opponent when a creature of its player dies")
        .interaction(&[BOLT])
        .hand(P0, &[ROBOT, BOLT])
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .player_counters(P0, &[tickets(3)])
        .sticker_sheets(P0, &[SheetId::new(46)])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.player_counters(CounterKind::Ticket, 0),
            ME.casts(BOLT),
            ME.targets(ROBOT),
            Resolve,
            Resolve,
            ME.life(21),
            THEM.life(19),
        ]),
    Scenario::new("sheet 47's ability switches power and toughness")
        .hand(P0, &[ROBOT])
        .battlefield(P0, &[FLIER, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .player_counters(P0, &[tickets(1)])
        .sticker_sheets(P0, &[SheetId::new(47)])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(FLIER),
            ME.puts_sticker(0, FIRST),
            ME.player_counters(CounterKind::Ticket, 0),
            ME.activates_granted(FLIER, 0),
            Resolve,
            ME.pt(FLIER, 1, 3),
        ]),
    Scenario::new("sheet 47's attacker gets +5/+5")
        .hand(P0, &[ROBOT])
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .player_counters(P0, &[tickets(3)])
        .sticker_sheets(P0, &[SheetId::new(47)])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.player_counters(CounterKind::Ticket, 0),
            ME.attacks_with(BEARS),
            Resolve,
            ME.pt(BEARS, 7, 7),
        ]),
    Scenario::new("sheet 48's creature gets a counter from a land")
        .hand(P0, &[ROBOT, MOUNTAIN])
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .player_counters(P0, &[tickets(1)])
        .sticker_sheets(P0, &[SheetId::new(48)])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            ME.player_counters(CounterKind::Ticket, 0),
            ME.plays(MOUNTAIN),
            Resolve,
            ME.pt(BEARS, 3, 3),
        ]),
    Scenario::new("sheet 48 shrinks a creature that blocks its bearer")
        .interaction(&[WARRIOR])
        .hand(P0, &[ROBOT])
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[WARRIOR])
        .player_counters(P0, &[tickets(3)])
        .sticker_sheets(P0, &[SheetId::new(48)])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.player_counters(CounterKind::Ticket, 0),
            ME.attacks_with(BEARS),
            THEM.chooses(DecisionKind::Blocker, WARRIOR),
            Resolve,
            THEM.has(Zone::Graveyard, WARRIOR, 1),
            ME.has(Zone::Battlefield, BEARS, 1),
        ]),
];
