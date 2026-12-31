//! The ability stickers of sheets 9 to 16 on a creature (see [CR 123.7]): each is paid for with
//! its printed ticket cost, and its ability works as the creature's own.
//!
//! [CR 123.7]: https://yawgatog.com/resources/magic-rules/#R1237

use vellum_card::{CounterKind, SheetId};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Counters, ME, Resolve, THEM, advance_to};

use crate::{names, props};

const ROBOT: &str = names::TICKETOMATON;
const BEARS: &str = props::GREEN_CREATURE.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const FLIER: &str = props::FLIER.card;
const MURDER: &str = names::MURDER;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = "Swamp";

/// The places of the two ability stickers of a sheet.
const FIRST: u8 = SheetId::FIRST_ABILITY;
const SECOND: u8 = FIRST + 1;

const SLIMY: &[SheetId] = &[SheetId::new(9)];
const SPOOKY: &[SheetId] = &[SheetId::new(10)];
const MYSTIC: &[SheetId] = &[SheetId::new(11)];
const NARROW: &[SheetId] = &[SheetId::new(12)];
const JUGGLER: &[SheetId] = &[SheetId::new(13)];
const MYR: &[SheetId] = &[SheetId::new(14)];
const OTTER: &[SheetId] = &[SheetId::new(15)];
const KAVU: &[SheetId] = &[SheetId::new(16)];

/// The one ticket that Ticketomaton gets makes these up to a cost of two, three or four.
const fn tickets(count: u8) -> &'static [Counters] {
    match count {
        1 => &[Counters {
            kind: CounterKind::Ticket,
            count: 1,
        }],
        2 => &[Counters {
            kind: CounterKind::Ticket,
            count: 2,
        }],
        _ => &[Counters {
            kind: CounterKind::Ticket,
            count: 3,
        }],
    }
}

/// Ticketomaton enters, and its sticker goes on Grizzly Bears.
const fn stickered(title: &'static str, sheet: &'static [SheetId], cost: u8) -> Scenario {
    Scenario::new(title)
        .hand(P0, &[ROBOT])
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .player_counters(P0, tickets(cost - 1))
        .sticker_sheets(P0, sheet)
}

pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[(ROBOT, ON_A_CREATURE)];

pub const ON_A_CREATURE: &[Scenario] = &[
    stickered("a bushido sticker pumps its blocked creature", SLIMY, 2)
        .battlefield(P1, &[WOLF])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            ME.player_counters(CounterKind::Ticket, 0),
            ME.attacks_with(BEARS),
            THEM.chooses(DecisionKind::Blocker, WOLF),
            Resolve,
            ME.pt(BEARS, 4, 4),
        ]),
    stickered("a double strike sticker deals combat damage twice", SLIMY, 3).actions(&[
        ME.casts(ROBOT),
        Resolve,
        Resolve,
        ME.picks_up_to(BEARS),
        ME.puts_sticker(0, SECOND),
        ME.player_counters(CounterKind::Ticket, 0),
        ME.attacks_with(BEARS),
        advance_to(1, TurnStep::PostcombatMain),
        THEM.life(16),
    ]),
    stickered("a vigilance sticker keeps its attacker untapped", SPOOKY, 2).actions(&[
        ME.casts(ROBOT),
        Resolve,
        Resolve,
        ME.picks_up_to(BEARS),
        ME.puts_sticker(0, FIRST),
        ME.player_counters(CounterKind::Ticket, 0),
        ME.attacks_with(BEARS),
        ME.tapped(BEARS, 0),
    ]),
    stickered("a tapping sticker taps a target creature", SPOOKY, 4)
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[WOLF])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.player_counters(CounterKind::Ticket, 0),
            ME.activates_granted(BEARS, 0),
            ME.targets(WOLF),
            Resolve,
            THEM.tapped(WOLF, 1),
            ME.tapped(BEARS, 1),
        ]),
    stickered("a lifelink sticker gains its controller life", MYSTIC, 2).actions(&[
        ME.casts(ROBOT),
        Resolve,
        Resolve,
        ME.picks_up_to(BEARS),
        ME.puts_sticker(0, FIRST),
        ME.player_counters(CounterKind::Ticket, 0),
        ME.attacks_with(BEARS),
        advance_to(1, TurnStep::PostcombatMain),
        ME.life(22),
        THEM.life(18),
    ]),
    stickered("a sticker forces a block and grows against the blocker", MYSTIC, 3)
        .battlefield(P1, &[WOLF])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.player_counters(CounterKind::Ticket, 0),
            ME.attacks_with(BEARS),
            // Only a 3/3 attacker takes the 3/3 blocker with it.
            THEM.has(Zone::Graveyard, WOLF, 1),
        ]),
    stickered("an attack sticker gains its controller 2 life", NARROW, 2).actions(&[
        ME.casts(ROBOT),
        Resolve,
        Resolve,
        ME.picks_up_to(BEARS),
        ME.puts_sticker(0, FIRST),
        ME.player_counters(CounterKind::Ticket, 0),
        ME.attacks_with(BEARS),
        Resolve,
        ME.life(22),
    ]),
    stickered("a vigilance and reach sticker blocks a flier", NARROW, 3)
        .battlefield(P1, &[FLIER])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.player_counters(CounterKind::Ticket, 0),
            ME.done_attacking(),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(FLIER),
            ME.chooses(DecisionKind::Blocker, BEARS),
        ]),
    stickered("a bolster sticker puts a counter on the smallest creature", JUGGLER, 2).actions(&[
        ME.casts(ROBOT),
        Resolve,
        Resolve,
        ME.picks_up_to(BEARS),
        ME.puts_sticker(0, FIRST),
        ME.player_counters(CounterKind::Ticket, 0),
        ME.attacks_with(BEARS),
        Resolve,
        ME.chooses(DecisionKind::ChooseObject, BEARS),
        ME.counters(BEARS, CounterKind::PlusOne, 1),
    ]),
    stickered("an indestructible sticker keeps its creature from Murder", JUGGLER, 4)
        .interaction(&[MURDER])
        .hand(P0, &[ROBOT, MURDER])
        .battlefield(
            P0,
            &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, SWAMP, SWAMP, SWAMP],
        )
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.player_counters(CounterKind::Ticket, 0),
            ME.casts(MURDER),
            ME.targets(BEARS),
            Resolve,
            ME.has(Zone::Battlefield, BEARS, 1),
        ]),
    stickered("an attack sticker scries 1", MYR, 2).actions(&[
        ME.casts(ROBOT),
        Resolve,
        Resolve,
        ME.picks_up_to(BEARS),
        ME.puts_sticker(0, FIRST),
        ME.player_counters(CounterKind::Ticket, 0),
        ME.attacks_with(BEARS),
        Resolve,
        ME.deciding(DecisionKind::ChooseUpTo, 2),
    ]),
    stickered("a sticker destroys an artifact as its creature leaves", MYR, 3)
        .interaction(&[MURDER])
        .hand(P0, &[ROBOT, MURDER])
        .battlefield(
            P0,
            &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, SWAMP, SWAMP, SWAMP],
        )
        .battlefield(P1, &[THOPTER])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.player_counters(CounterKind::Ticket, 0),
            ME.casts(MURDER),
            ME.targets(BEARS),
            Resolve,
            ME.targets(THOPTER),
            Resolve,
            ME.yes(),
            THEM.has(Zone::Graveyard, THOPTER, 1),
        ]),
    stickered("a haste sticker lets a new creature attack", OTTER, 2).actions(&[
        ME.casts(ROBOT),
        Resolve,
        Resolve,
        ME.picks_up_to(BEARS),
        ME.puts_sticker(0, FIRST),
        ME.player_counters(CounterKind::Ticket, 0),
        ME.activates_granted(BEARS, 0),
        ME.targets(ROBOT),
        Resolve,
        ME.passes(),
        ME.attacks_with(ROBOT),
    ]),
    stickered("a deathtouch and lifelink sticker kills its blocker", OTTER, 4)
        .battlefield(P1, &[WOLF])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, SECOND),
            ME.player_counters(CounterKind::Ticket, 0),
            ME.attacks_with(BEARS),
            THEM.chooses(DecisionKind::Blocker, WOLF),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Graveyard, WOLF, 1),
            ME.life(22),
        ]),
    stickered("a death sticker returns a creature to its owner's hand", KAVU, 2)
        .interaction(&[MURDER])
        .hand(P0, &[ROBOT, MURDER])
        .battlefield(
            P0,
            &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, SWAMP, SWAMP, SWAMP],
        )
        .battlefield(P1, &[WOLF])
        .actions(&[
            ME.casts(ROBOT),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.puts_sticker(0, FIRST),
            ME.player_counters(CounterKind::Ticket, 0),
            ME.casts(MURDER),
            ME.targets(BEARS),
            Resolve,
            ME.targets(WOLF),
            Resolve,
            ME.yes(),
            THEM.has(Zone::Hand, WOLF, 1),
        ]),
    stickered("an attack sticker pumps its controller's creatures", KAVU, 4).actions(&[
        ME.casts(ROBOT),
        Resolve,
        Resolve,
        ME.picks_up_to(BEARS),
        ME.puts_sticker(0, SECOND),
        ME.player_counters(CounterKind::Ticket, 0),
        ME.attacks_with(BEARS),
        Resolve,
        ME.pt(BEARS, 3, 3),
        ME.pt(ROBOT, 3, 3),
    ]),
];
