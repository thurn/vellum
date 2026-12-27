//! Modal triggered abilities ([CR 700.2b]): "The controller of a modal triggered ability chooses
//! the mode(s) as part of putting that ability on the stack. If one of the modes would be
//! illegal (due to an inability to choose legal targets, for example), that mode can’t be
//! chosen. If no mode is chosen, the ability is removed from the stack."
//!
//! [CR 700.2b]: https://yawgatog.com/resources/magic-rules/#R7002b

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const MOMO: &str = names::MOMO_PLAYFUL_PET;
const BUMI: &str = names::BUMI_KING_OF_THREE_TRIALS;
const ZUKO: &str = names::ZUKO_CONFLICTED;
const CREATURE: &str = props::GREEN_CREATURE.card;
const BOLT: &str = names::LIGHTNING_BOLT;
const LESSON: &str = names::EARTHBENDING_LESSON;
const FLASH: &str = props::FLASH_CREATURE.card;

/// `who` chooses the mode printed at `index`, counted from 0.
const fn mode(who: Player, index: u8) -> Action {
    who.answers(DecisionKind::Mode, Pick::Number { n: index as u64 })
}

/// `who` chooses no more modes.
const fn no_more(who: Player) -> Action {
    who.answers(DecisionKind::Mode, Pick::Pass)
}

/// Momo, Playful Pet's "When Momo leaves the battlefield, choose one —": the mode is chosen
/// before anyone may respond, and a mode with no legal target is not offered.
pub const CHOOSE_ONE: &[Scenario] = &[
    Scenario::new("Momo leaves and its controller chooses the counter for a creature")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOMO, CREATURE, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(MOMO),
            Resolve,
            mode(ME, 1),
            stack(1),
            Resolve,
            ME.counters(CREATURE, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("Momo leaves with no creature to target and only two modes are offered")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOMO, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(MOMO),
            Resolve,
            ME.deciding(DecisionKind::Mode, 2),
            mode(ME, 0),
            stack(1),
            Resolve,
            ME.controls("Food Token", 1),
        ]),
];

/// Bumi enters from its controller's hand with these cards in their graveyard.
const fn bumi_enters(title: &'static str, graveyard: &'static [&'static str]) -> Scenario {
    Scenario::new(title)
        .battlefield(P0, &[names::FOREST; 6])
        .hand(P0, &[BUMI])
        .graveyard(P0, graveyard)
}

/// Bumi, King of Three Trials' "choose up to X, where X is the number of Lesson cards in your
/// graveyard —": at most X modes, each once, and with X at 0 nothing is asked and the ability
/// leaves the stack.
pub const UP_TO: &[Scenario] = &[
    bumi_enters(
        "Two Lessons in the graveyard let Bumi's controller choose two modes",
        &[LESSON, LESSON],
    )
    .interaction(&[LESSON])
    .actions(&[
        ME.casts(BUMI),
        Resolve,
        mode(ME, 0),
        mode(ME, 2),
        stack(1),
        Resolve,
        ME.counters(BUMI, CounterKind::PlusOne, 3),
        ME.counters(names::FOREST, CounterKind::PlusOne, 3),
    ]),
    bumi_enters(
        "Bumi's controller chooses one mode of the two they may",
        &[LESSON, LESSON],
    )
    .interaction(&[LESSON])
    .actions(&[
        ME.casts(BUMI),
        Resolve,
        mode(ME, 0),
        no_more(ME),
        stack(1),
        Resolve,
        ME.counters(BUMI, CounterKind::PlusOne, 3),
        ME.counters(names::FOREST, CounterKind::PlusOne, 0),
    ]),
    bumi_enters(
        "With no Lesson in the graveyard Bumi's ability is removed from the stack",
        &[CREATURE],
    )
    .actions(&[
        ME.casts(BUMI),
        Resolve,
        stack(0),
        ME.counters(BUMI, CounterKind::PlusOne, 0),
    ]),
];

/// Zuko, Conflicted's "choose one that hasn't been chosen and you lose 2 life —": a mode chosen
/// before is not offered again, and Zuko returned by its last mode is a new object with every
/// mode to choose, whose ability its new controller chooses for (see CR 400.7).
pub const UNCHOSEN: &[Scenario] = &[
    Scenario::new("Zuko's controller can't choose the same mode on their next turn")
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &[ZUKO])
        .library(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .library(P1, &[names::ISLAND, names::ISLAND])
        .actions(&[
            ME.deciding(DecisionKind::Mode, 4),
            mode(ME, 1),
            Resolve,
            ME.counters(ZUKO, CounterKind::PlusOne, 1),
            ME.life(18),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::Draw),
            ME.passes(),
            ME.deciding(DecisionKind::Mode, 3),
            mode(ME, 2),
            Resolve,
            ME.life(16),
        ]),
    Scenario::new("Zuko returns under the opponent's control with every mode to choose")
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &[ZUKO])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .library(P1, &[names::ISLAND, names::ISLAND])
        .actions(&[
            mode(ME, 3),
            Resolve,
            THEM.controls(ZUKO, 1),
            ME.life(18),
            advance_to(2, TurnStep::Draw),
            THEM.passes(),
            THEM.deciding(DecisionKind::Mode, 4),
            mode(THEM, 0),
            Resolve,
            THEM.life(18),
            THEM.has_cards(Zone::Hand, 2),
        ]),
];

const EXEMPLARS: &str = names::OJUTAI_EXEMPLARS;
const REGENT: &str = names::DEATHBRINGER_REGENT;
const NARSET: &str = names::NARSET_TRANSCENDENT;
const SWORDS: &str = names::SWORDS_TO_PLOWSHARES;

/// `who` passes priority.
const fn pass(who: Player) -> Action {
    who.passes()
}

/// A 4/4 creature, to block Ojutai Exemplars.
const BEARS_OF_ITS_SIZE: &[Permanent] =
    &[Permanent::new(CREATURE).counters(CounterKind::PlusOne, 2)];

/// Ojutai Exemplars' three modes: one is chosen as the trigger goes on the stack, only the
/// first targets, and the last returns the card to its owner as a new object.
pub const EXEMPLAR_MODES: &[Scenario] = &[
    Scenario::new("Ojutai Exemplars taps the creature its trigger targets")
        .interaction(&[BOLT])
        .battlefield(P0, &[EXEMPLARS, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[CREATURE])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            mode(ME, 0),
            ME.targets(CREATURE),
            stack(2),
            Resolve,
            THEM.tapped(CREATURE, 1),
        ]),
    Scenario::new("Ojutai Exemplars has lifelink only until the turn ends")
        .interaction(&[BOLT])
        .battlefield(P0, &[EXEMPLARS, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .library(P1, &[names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            mode(ME, 1),
            Resolve,
            Resolve,
            pass(ME),
            ME.attacks_with(EXEMPLARS),
            advance_to(1, TurnStep::End),
            ME.life(24),
            THEM.life(13),
            advance_to(3, TurnStep::Draw),
            pass(ME),
            pass(ME),
            ME.attacks_with(EXEMPLARS),
            advance_to(3, TurnStep::End),
            ME.life(24),
            THEM.life(9),
        ]),
    Scenario::new("Ojutai Exemplars' first strike kills a blocker of its size unharmed")
        .interaction(&[BOLT])
        .battlefield(P0, &[EXEMPLARS, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .permanents(P1, BEARS_OF_ITS_SIZE)
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            mode(ME, 1),
            Resolve,
            Resolve,
            pass(ME),
            ME.attacks_with(EXEMPLARS),
            THEM.chooses(DecisionKind::Blocker, CREATURE),
            ME.controls(EXEMPLARS, 1),
            THEM.controls(CREATURE, 0),
        ]),
    Scenario::new("Ojutai Exemplars returns tapped without its counter")
        .interaction(&[BOLT])
        .battlefield(P0, &[names::MOUNTAIN])
        .permanents(
            P0,
            &[Permanent::new(EXEMPLARS).counters(CounterKind::PlusOne, 1)],
        )
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            mode(ME, 2),
            Resolve,
            ME.tapped(EXEMPLARS, 1),
            ME.counters(EXEMPLARS, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("Ojutai Exemplars exiled in response stays in exile")
        .interaction(&[BOLT, SWORDS])
        .battlefield(P0, &[EXEMPLARS, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[names::PLAINS])
        .hand(P1, &[SWORDS])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            mode(ME, 2),
            THEM.casts(SWORDS),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, EXEMPLARS, 1),
            ME.controls(EXEMPLARS, 0),
        ]),
    Scenario::new("A stolen Ojutai Exemplars returns under its owner's control")
        .interaction(&[BOLT, names::ACT_OF_TREASON])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[EXEMPLARS])
        .battlefield(P1, &[names::MOUNTAIN; 4])
        .hand(P1, &[BOLT, names::ACT_OF_TREASON])
        .actions(&[
            THEM.casts(names::ACT_OF_TREASON),
            Resolve,
            THEM.controls(EXEMPLARS, 1),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            mode(THEM, 2),
            Resolve,
            ME.controls(EXEMPLARS, 1),
            ME.tapped(EXEMPLARS, 1),
        ]),
];

const S: &str = names::SWAMP;
/// Seven lands for Deathbringer Regent and three, or two, other creatures.
const THREE_AND_LANDS: &[&str] = &[CREATURE, CREATURE, CREATURE, S, S, S, S, S, S, S];
const TWO_AND_LANDS: &[&str] = &[CREATURE, CREATURE, S, S, S, S, S, S, S];

/// Deathbringer Regent cast from its controller's hand: they have the creatures of `mine`,
/// and the opponent has `theirs`, two creatures and perhaps a land.
const fn regent(
    title: &'static str,
    mine: &'static [&'static str],
    theirs: &'static [&'static str],
) -> Scenario {
    Scenario::new(title)
        .battlefield(P0, mine)
        .hand(P0, &[REGENT])
        .battlefield(P1, theirs)
}

const TWO: &[&str] = &[CREATURE, CREATURE];
const TWO_AND_MOUNTAIN: &[&str] = &[CREATURE, CREATURE, names::MOUNTAIN];
const TWO_AND_PLAINS: &[&str] = &[CREATURE, CREATURE, names::PLAINS];

/// Deathbringer Regent's "if you cast it from your hand and there are five or more other
/// creatures on the battlefield", asked as it enters and again as the ability resolves
/// (see CR 603.4).
pub const REGENT_SWEEP: &[Scenario] = &[
    regent(
        "Deathbringer Regent destroys five other creatures and stays",
        THREE_AND_LANDS,
        TWO,
    )
    .actions(&[
        ME.casts(REGENT),
        Resolve,
        Resolve,
        ME.controls(REGENT, 1),
        ME.controls(CREATURE, 0),
        THEM.controls(CREATURE, 0),
    ]),
    regent(
        "Deathbringer Regent leaves four other creatures alone",
        TWO_AND_LANDS,
        TWO,
    )
    .actions(&[
        ME.casts(REGENT),
        Resolve,
        stack(0),
        ME.controls(CREATURE, 2),
        THEM.controls(CREATURE, 2),
    ]),
    regent(
        "A creature killed in response leaves four and Deathbringer Regent destroys none",
        THREE_AND_LANDS,
        TWO_AND_MOUNTAIN,
    )
    .interaction(&[BOLT])
    .hand(P1, &[BOLT])
    .actions(&[
        ME.casts(REGENT),
        Resolve,
        pass(ME),
        THEM.casts(BOLT),
        THEM.targets(CREATURE),
        Resolve,
        ME.controls(CREATURE, 2),
        THEM.controls(CREATURE, 2),
    ]),
    regent(
        "Deathbringer Regent exiled in response still destroys the other creatures",
        THREE_AND_LANDS,
        TWO_AND_PLAINS,
    )
    .interaction(&[SWORDS])
    .hand(P1, &[SWORDS])
    .actions(&[
        ME.casts(REGENT),
        Resolve,
        pass(ME),
        THEM.casts(SWORDS),
        THEM.targets(REGENT),
        Resolve,
        ME.controls(CREATURE, 0),
        THEM.controls(CREATURE, 0),
    ]),
    Scenario::new("A reanimated Deathbringer Regent destroys nothing")
        .interaction(&[names::ZOMBIFY])
        .battlefield(
            P0,
            &[CREATURE, CREATURE, CREATURE, CREATURE, CREATURE, S, S, S, S],
        )
        .hand(P0, &[names::ZOMBIFY])
        .graveyard(P0, &[REGENT])
        .actions(&[
            ME.casts(names::ZOMBIFY),
            Resolve,
            stack(0),
            ME.controls(CREATURE, 5),
        ]),
];

/// Narset Transcendent with `loyalty` counters.
const fn narset(loyalty: u8) -> Permanent {
    Permanent::new(NARSET).counters(CounterKind::Loyalty, loyalty)
}

const SIX: &[Permanent] = &[narset(6)];
const NINE: &[Permanent] = &[narset(9)];

/// Whether the opponent can cast `card` from their hand.
const fn opponent_can_cast(card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P1,
        zone: Zone::Hand,
        card,
        available,
    })
}

/// Narset Transcendent's three loyalty abilities.
pub const NARSET_LOYALTY: &[Scenario] = &[
    Scenario::new(
        "Narset puts a noncreature, nonland card from the top into her controller's hand",
    )
    .interaction(&[BOLT])
    .permanents(P0, SIX)
    .library(P0, &[BOLT, names::ISLAND])
    .actions(&[
        ME.activates(NARSET, 0),
        Resolve,
        ME.yes(),
        ME.has(Zone::Hand, BOLT, 1),
        ME.counters(NARSET, CounterKind::Loyalty, 7),
    ]),
    Scenario::new("A card Narset's controller declines stays on top")
        .interaction(&[BOLT])
        .permanents(P0, SIX)
        .library(P0, &[BOLT, names::ISLAND])
        .actions(&[
            ME.activates(NARSET, 0),
            Resolve,
            ME.no(),
            ME.library_top(&[BOLT]),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("Narset leaves a creature card on top")
        .permanents(P0, SIX)
        .library(P0, &[CREATURE, names::ISLAND])
        .actions(&[
            ME.activates(NARSET, 0),
            Resolve,
            ME.library_top(&[CREATURE]),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("Narset leaves a land card on top")
        .permanents(P0, SIX)
        .library(P0, &[names::ISLAND, names::FOREST])
        .actions(&[
            ME.activates(NARSET, 0),
            Resolve,
            ME.library_top(&[names::ISLAND]),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("The next instant cast from hand gains rebound, not one cast from exile")
        .interaction(&[BOLT, names::LIGHTNING_STRIKE, names::RECKLESS_IMPULSE])
        .permanents(P0, SIX)
        .battlefield(P0, &[names::MOUNTAIN; 5])
        .hand(P0, &[names::RECKLESS_IMPULSE, BOLT])
        .library(
            P0,
            &[
                names::LIGHTNING_STRIKE,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .library(P1, &[names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(names::RECKLESS_IMPULSE),
            Resolve,
            ME.activates(NARSET, 1),
            Resolve,
            // The Strike that the Impulse exiled.
            ME.casts(names::LIGHTNING_STRIKE),
            ME.targets_player(THEM),
            Resolve,
            ME.has(Zone::Graveyard, names::LIGHTNING_STRIKE, 1),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, BOLT, 1),
            THEM.life(14),
        ]),
    Scenario::new("Narset's rebound grant ends with the turn")
        .interaction(&[BOLT])
        .permanents(P0, SIX)
        .battlefield(P0, &[names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .library(P1, &[names::ISLAND, names::ISLAND])
        .actions(&[
            ME.activates(NARSET, 1),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            pass(THEM),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.has(Zone::Graveyard, BOLT, 1),
        ]),
    Scenario::new("Narset's emblem stops an opponent's instant but not a creature with flash")
        .interaction(&[BOLT])
        .permanents(P0, NINE)
        .battlefield(
            P1,
            &[names::MOUNTAIN, names::SWAMP, names::SWAMP, names::SWAMP],
        )
        .hand(P1, &[BOLT, FLASH])
        .actions(&[
            ME.activates(NARSET, 2),
            Resolve,
            pass(ME),
            opponent_can_cast(BOLT, false),
            opponent_can_cast(FLASH, true),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (MOMO, CHOOSE_ONE),
    (BUMI, UP_TO),
    (ZUKO, UNCHOSEN),
    (EXEMPLARS, EXEMPLAR_MODES),
    (REGENT, REGENT_SWEEP),
    (NARSET, NARSET_LOYALTY),
];
