//! A size that two dice decide as a creature enters ([CR 707.2]), and a die's result exchanged with
//! the base power or toughness of a creature ([CR 706.2]). Vedalken Squirrel-Whacker.
//!
//! [CR 706.2]: https://yawgatog.com/resources/magic-rules/#R7062
//! [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::names;

const WHACKER: &str = names::VEDALKEN_SQUIRREL_WHACKER;

/// "{1}, {T}: Roll X six-sided dice, where X is the number of Bobbleheads you control. Create a tapped
/// Treasure token for each even result."
const BOBBLEHEAD: &str = names::LUCK_BOBBLEHEAD;
/// "{6}, Roll a d8: Monstrosity X, where X is the result."
const GOLEM: &str = names::CLAY_GOLEM;
/// "After you roll a die, you may pay 1 life. If you do, increase or decrease the result by 1. Do this
/// only once each turn. Whenever you roll a 6, create a 2/2 Zombie Employee."
const NIGHT_SHIFT: &str = names::NIGHT_SHIFT_OF_THE_LIVING_DEAD;
/// "{1}: Target creature you control has base power and toughness 7/7 until end of turn."
const GIGANTOMANCER: &str = names::GIGANTOMANCER;
/// "You may have this creature enter as a copy of any creature on the battlefield."
const CLONE: &str = names::CLONE;
/// "{2}: This artifact becomes a copy of target artifact, creature, enchantment, or land until end of
/// turn."
const MIRROR: &str = names::MIRAGE_MIRROR;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const TREASURE: &str = "Treasure Token";

/// `player` takes the option that shows `n`: a die by its result.
const fn number(player: Player, n: u64) -> Action {
    player.answers(DecisionKind::Mode, Pick::Number { n })
}

/// The player exchanges the die with the base power.
const POWER: Action = number(ME, 0);
/// The player exchanges the die with the base toughness.
const TOUGHNESS: Action = number(ME, 1);
/// The player exchanges no die.
const DECLINE: Action = ME.answers(DecisionKind::Mode, Pick::Done);

/// `player` rolls as many d6 as they have Bobbleheads.
const fn rolls(player: Player) -> Action {
    player.activates(BOBBLEHEAD, 1)
}

/// Player 0 can cast the Squirrel-Whacker and then roll one d6.
const CAST_AND_ROLL: Scenario = Scenario::setup()
    .interaction(&[BOBBLEHEAD])
    .hand(P0, &[WHACKER])
    .battlefield(P0, &[BOBBLEHEAD, ISLAND, ISLAND, ISLAND, ISLAND, MOUNTAIN]);

/// Player 0 can roll one d6 beside a Squirrel-Whacker that rolled nothing as it entered, 0/0 with a
/// +1/+1 counter.
const COUNTER_AND_DIE: Scenario = Scenario::setup().interaction(&[BOBBLEHEAD]).permanents(
    P0,
    &[
        Permanent::new(WHACKER).counters(CounterKind::PlusOne, 1),
        Permanent::new(BOBBLEHEAD),
        Permanent::new(MOUNTAIN),
    ],
);

const EXCHANGED: &[Scenario] = &[
    Scenario::setup()
        .titled("the first roll is its base power and the second its base toughness")
        .hand(P0, &[WHACKER])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .rolls(&[2, 5])
        .actions(&[ME.casts(WHACKER), Resolve, ME.pt(WHACKER, 2, 5)]),
    CAST_AND_ROLL
        .titled("a 3 exchanged with a base power of 2 is a 2")
        .rolls(&[2, 5, 3])
        .actions(&[
            ME.casts(WHACKER),
            Resolve,
            rolls(ME),
            Resolve,
            ME.deciding(DecisionKind::Mode, 2),
            number(ME, 3),
            ME.deciding(DecisionKind::Mode, 2),
            POWER,
            ME.pt(WHACKER, 3, 5),
            ME.controls(TREASURE, 1),
        ]),
    CAST_AND_ROLL
        .titled("a 4 exchanged with a base toughness of 5 is a 5")
        .rolls(&[2, 5, 4])
        .actions(&[
            ME.casts(WHACKER),
            Resolve,
            rolls(ME),
            Resolve,
            number(ME, 4),
            TOUGHNESS,
            ME.pt(WHACKER, 2, 4),
            ME.controls(TREASURE, 0),
        ]),
    CAST_AND_ROLL
        .titled("declining leaves the roll and the creature as they were")
        .rolls(&[2, 5, 4])
        .actions(&[
            ME.casts(WHACKER),
            Resolve,
            rolls(ME),
            Resolve,
            DECLINE,
            ME.pt(WHACKER, 2, 5),
            ME.controls(TREASURE, 1),
        ]),
    COUNTER_AND_DIE
        .titled("a +1/+1 counter is no part of the exchanged base toughness")
        .rolls(&[5])
        .actions(&[
            rolls(ME),
            Resolve,
            number(ME, 5),
            TOUGHNESS,
            ME.pt(WHACKER, 1, 6),
            // 0 is even, and 1 is not.
            ME.controls(TREASURE, 1),
        ]),
    COUNTER_AND_DIE
        .titled("one result of two dice is exchanged")
        .permanents(
            P0,
            &[
                Permanent::new(WHACKER).counters(CounterKind::PlusOne, 1),
                Permanent::new(BOBBLEHEAD),
                Permanent::new(BOBBLEHEAD),
                Permanent::new(MOUNTAIN),
            ],
        )
        .rolls(&[3, 5])
        .actions(&[
            rolls(ME),
            Resolve,
            ME.deciding(DecisionKind::Mode, 3),
            number(ME, 3),
            POWER,
            ME.pt(WHACKER, 4, 1),
            ME.controls(TREASURE, 1),
            stack(0),
        ]),
    COUNTER_AND_DIE
        .titled("two Squirrel-Whackers each exchange a result, the second what the first left")
        .permanents(
            P0,
            &[
                Permanent::new(WHACKER).counters(CounterKind::PlusOne, 1),
                Permanent::new(WHACKER).counters(CounterKind::PlusOne, 2),
                Permanent::new(BOBBLEHEAD),
                Permanent::new(MOUNTAIN),
            ],
        )
        .rolls(&[5])
        .actions(&[
            rolls(ME),
            Resolve,
            ME.picks(WHACKER),
            number(ME, 5),
            POWER,
            number(ME, 0),
            TOUGHNESS,
            ME.pt(WHACKER, 6, 1),
            ME.controls(TREASURE, 1),
        ]),
    COUNTER_AND_DIE
        .titled("an exchange replaces a size set until end of turn, and the result can be 7")
        .interaction(&[BOBBLEHEAD, GIGANTOMANCER])
        .permanents(
            P0,
            &[
                Permanent::new(WHACKER).counters(CounterKind::PlusOne, 1),
                Permanent::new(GIGANTOMANCER),
                Permanent::new(BOBBLEHEAD),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
            ],
        )
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4])
        .rolls(&[4])
        .actions(&[
            ME.activates(GIGANTOMANCER, 0),
            ME.targets(WHACKER),
            Resolve,
            ME.pt(WHACKER, 8, 8),
            rolls(ME),
            Resolve,
            number(ME, 4),
            POWER,
            ME.pt(WHACKER, 5, 8),
            ME.controls(TREASURE, 0),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            // The new base power stays, and the 7 for its toughness has ended.
            ME.pt(WHACKER, 5, 1),
        ]),
    COUNTER_AND_DIE
        .titled("a result is paid for before it is exchanged")
        .interaction(&[BOBBLEHEAD, NIGHT_SHIFT])
        .battlefield(P0, &[NIGHT_SHIFT])
        .rolls(&[6])
        .actions(&[
            rolls(ME),
            Resolve,
            // Night Shift lowers the 6 to 5.
            number(ME, 6),
            number(ME, 0),
            number(ME, 5),
            POWER,
            ME.life(19),
            ME.pt(WHACKER, 6, 1),
            ME.controls(TREASURE, 1),
            // The 6 is gone, so nothing triggers on it.
            stack(0),
        ]),
    COUNTER_AND_DIE
        .titled("a d8 is not exchanged")
        .interaction(&[GOLEM])
        .permanents(
            P0,
            &[
                Permanent::new(WHACKER).counters(CounterKind::PlusOne, 1),
                Permanent::new(GOLEM),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
            ],
        )
        .rolls(&[5])
        .actions(&[
            ME.activates(GOLEM, 0),
            Resolve,
            ME.counters(GOLEM, CounterKind::PlusOne, 5),
            ME.pt(WHACKER, 1, 1),
        ]),
    COUNTER_AND_DIE
        .titled("an opponent's roll is not exchanged")
        .permanents(
            P0,
            &[Permanent::new(WHACKER).counters(CounterKind::PlusOne, 1)],
        )
        .battlefield(P1, &[BOBBLEHEAD, MOUNTAIN])
        .rolls(&[6])
        .actions(&[
            rolls(THEM),
            THEM.controls(TREASURE, 1),
            ME.pt(WHACKER, 1, 1),
        ]),
    COUNTER_AND_DIE
        .titled("each roll of an entering Squirrel-Whacker is exchanged before the next is made")
        .interaction(&[CLONE])
        .hand(P0, &[CLONE])
        .permanents(
            P0,
            &[
                Permanent::new(WHACKER).counters(CounterKind::PlusOne, 1),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
            ],
        )
        .rolls(&[4, 6])
        .actions(&[
            ME.casts(CLONE),
            Resolve,
            ME.picks_up_to(WHACKER),
            // The first roll, a 4 for the base power of 0.
            number(ME, 4),
            POWER,
            // The second, a 6 for the base power that is now 4.
            number(ME, 6),
            POWER,
            // The first one is a 6/0 with its counter. The new one is a 0/4.
            ME.pt(WHACKER, 7, 1),
            ME.controls(WHACKER, 2),
        ]),
    CAST_AND_ROLL
        .titled("what becomes a copy later has the size that was rolled")
        .interaction(&[MIRROR])
        .battlefield(
            P0,
            &[MIRROR, ISLAND, ISLAND, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN],
        )
        .rolls(&[2, 5])
        .actions(&[
            ME.casts(WHACKER),
            Resolve,
            ME.activates(MIRROR, 0),
            ME.targets(WHACKER),
            Resolve,
            ME.controls(WHACKER, 2),
            // Its battlefield position is before the original's.
            ME.pt(WHACKER, 2, 5),
        ]),
];

/// The rules-library scenarios of each card here, by the card's name.
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(WHACKER, EXCHANGED)];
