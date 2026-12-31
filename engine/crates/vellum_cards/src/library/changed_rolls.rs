//! What players choose about dice that have landed, before anything reads them: the roll that an
//! effect's controller ignores ([CR 706.6]), and the results that the player who rolled pays to raise
//! or lower ([CR 706.2a], [CR 706.2b]). Bamboozling Beeble, Night Shift of the Living Dead and
//! Xenosquirrels.
//!
//! [CR 706.2a]: https://yawgatog.com/resources/magic-rules/#R7062a
//! [CR 706.2b]: https://yawgatog.com/resources/magic-rules/#R7062b
//! [CR 706.6]: https://yawgatog.com/resources/magic-rules/#R7066

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::names;

const BEEBLE: &str = names::BAMBOOZLING_BEEBLE;
const NIGHT_SHIFT: &str = names::NIGHT_SHIFT_OF_THE_LIVING_DEAD;
const SQUIRRELS: &str = names::XENOSQUIRRELS;

/// "{1}, {T}: Roll X six-sided dice, where X is the number of Bobbleheads you control. Create a tapped
/// Treasure token for each even result."
const BOBBLEHEAD: &str = names::LUCK_BOBBLEHEAD;
/// "{6}, Roll a d8: Monstrosity X, where X is the result."
const GOLEM: &str = names::CLAY_GOLEM;
/// "If you would roll one or more dice, instead roll that many dice plus one and ignore the lowest
/// roll. Whenever you roll one or more dice, put a +1/+1 counter on Wyll."
const WYLL: &str = names::WYLL_BLADE_OF_FRONTIERS;
/// "At the beginning of combat on your turn, roll two six-sided dice. For each [4], it gains lifelink.
/// If you rolled doubles, it also gains double strike."
const CELEBR: &str = names::CELEBR_8000;
/// "Your life total can't change."
const EMPERION: &str = names::PLATINUM_EMPERION;
/// "This creature enters with X d6 of +1/+1 counters."
const HYDRA: &str = names::NEVERWINTER_HYDRA;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const ZOMBIE: &str = "Zombie Employee Token";
const TREASURE: &str = "Treasure Token";
/// The player in the third seat.
const THIRD: Player = Player(P2);

/// `player` takes the option that shows `n`: a die by its result, or the change to it.
const fn number(player: Player, n: u64) -> Action {
    player.answers(DecisionKind::Mode, Pick::Number { n })
}

/// The player whose die it is raises the result.
const UP: Action = number(ME, 1);
/// The player whose die it is lowers the result.
const DOWN: Action = number(ME, 0);
/// The player whose dice they are changes none of them.
const DECLINE: Action = ME.answers(DecisionKind::Mode, Pick::Done);

/// `player` rolls as many d6 as they have Bobbleheads.
const fn rolls(player: Player) -> Action {
    player.activates(BOBBLEHEAD, 1)
}

/// Player 0 can roll one d6.
const ONE_DIE: Scenario = Scenario::setup()
    .interaction(&[BOBBLEHEAD])
    .battlefield(P0, &[NIGHT_SHIFT, BOBBLEHEAD, MOUNTAIN]);

/// Player 0 can roll two d6 at a time, twice.
const TWO_DICE: Scenario = Scenario::setup()
    .interaction(&[BOBBLEHEAD])
    .battlefield(
        P0,
        &[NIGHT_SHIFT, BOBBLEHEAD, BOBBLEHEAD, MOUNTAIN, MOUNTAIN],
    )
    .library(P0, &[ISLAND; 4])
    .library(P1, &[ISLAND; 4]);

const PAID_LIFE: &[Scenario] = &[
    ONE_DIE
        .titled("a 5 raised to 6 is a 6 for all that reads or triggers on it")
        .rolls(&[5])
        .actions(&[
            rolls(ME),
            Resolve,
            ME.deciding(DecisionKind::Mode, 2),
            number(ME, 5),
            ME.deciding(DecisionKind::Mode, 2),
            UP,
            ME.life(19),
            ME.controls(TREASURE, 1),
            stack(1),
            Resolve,
            ME.controls(ZOMBIE, 1),
        ]),
    ONE_DIE
        .titled("a 6 lowered to 5 was never a 6")
        .rolls(&[6])
        .actions(&[
            rolls(ME),
            Resolve,
            number(ME, 6),
            DOWN,
            ME.life(19),
            ME.controls(TREASURE, 0),
            stack(0),
        ]),
    ONE_DIE
        .titled("a 6 raised to 7 is no 6 either")
        .rolls(&[6])
        .actions(&[
            rolls(ME),
            Resolve,
            number(ME, 6),
            UP,
            ME.life(19),
            ME.controls(TREASURE, 0),
            stack(0),
        ]),
    TWO_DICE
        .titled("declining pays nothing and leaves Night Shift for the next roll of the turn")
        .rolls(&[6, 3, 5, 1])
        .actions(&[
            rolls(ME),
            Resolve,
            ME.deciding(DecisionKind::Mode, 3),
            DECLINE,
            ME.life(20),
            stack(1),
            Resolve,
            ME.controls(ZOMBIE, 1),
            rolls(ME),
            Resolve,
            number(ME, 5),
            UP,
            ME.life(19),
            stack(1),
            Resolve,
            ME.controls(ZOMBIE, 2),
        ]),
    TWO_DICE
        .titled("Night Shift changes one die, then none until the next turn")
        .rolls(&[5, 5, 5, 1, 5, 3])
        .actions(&[
            rolls(ME),
            Resolve,
            // Two dice that show the same are one choice here.
            ME.deciding(DecisionKind::Mode, 2),
            number(ME, 5),
            UP,
            ME.life(19),
            stack(1),
            Resolve,
            rolls(ME),
            Resolve,
            stack(0),
            ME.life(19),
            advance_to(3, TurnStep::PrecombatMain),
            rolls(ME),
            Resolve,
            number(ME, 5),
            UP,
            ME.life(18),
            stack(1),
            Resolve,
            ME.controls(ZOMBIE, 2),
        ]),
    ONE_DIE
        .titled("two Night Shifts each change the same die once, in the order its player picks")
        .battlefield(P0, &[NIGHT_SHIFT, NIGHT_SHIFT, BOBBLEHEAD, MOUNTAIN])
        .rolls(&[4])
        .actions(&[
            rolls(ME),
            Resolve,
            ME.picks(NIGHT_SHIFT),
            number(ME, 4),
            UP,
            number(ME, 5),
            UP,
            ME.life(18),
            stack(2),
            Resolve,
            Resolve,
            ME.controls(ZOMBIE, 2),
        ]),
    ONE_DIE
        .titled("a player whose life total can't change can't pay it to change a roll")
        .interaction(&[BOBBLEHEAD, EMPERION])
        .battlefield(P0, &[NIGHT_SHIFT, BOBBLEHEAD, MOUNTAIN, EMPERION])
        .rolls(&[5])
        .actions(&[rolls(ME), Resolve, stack(0), ME.life(20)]),
    ONE_DIE
        .titled("an opponent's roll is not Night Shift's to change")
        .battlefield(P0, &[NIGHT_SHIFT])
        .battlefield(P1, &[BOBBLEHEAD, MOUNTAIN])
        .rolls(&[6])
        .actions(&[
            rolls(THEM),
            THEM.controls(TREASURE, 1),
            stack(0),
            ME.life(20),
        ]),
    ONE_DIE
        .titled("two players' Night Shifts are each spent apart")
        .battlefield(P1, &[NIGHT_SHIFT, BOBBLEHEAD, MOUNTAIN])
        .rolls(&[5, 5])
        .actions(&[
            rolls(ME),
            Resolve,
            number(ME, 5),
            UP,
            ME.life(19),
            Resolve,
            ME.passes(),
            rolls(THEM),
            Resolve,
            number(THEM, 5),
            number(THEM, 1),
            THEM.life(19),
            ME.life(19),
            stack(1),
            Resolve,
            THEM.controls(ZOMBIE, 1),
        ]),
];

/// Player 0 can roll two d6 beside Xenosquirrels with two +1/+1 counters.
const SQUIRRELS_AND_DICE: Scenario = Scenario::setup().interaction(&[BOBBLEHEAD]).permanents(
    P0,
    &[
        Permanent::new(SQUIRRELS).counters(CounterKind::PlusOne, 2),
        Permanent::new(BOBBLEHEAD),
        Permanent::new(BOBBLEHEAD),
        Permanent::new(MOUNTAIN),
    ],
);

/// Player 0 can roll one die beside Xenosquirrels with two +1/+1 counters.
const SQUIRRELS_AND_DIE: Scenario = Scenario::setup().interaction(&[BOBBLEHEAD]).permanents(
    P0,
    &[
        Permanent::new(SQUIRRELS).counters(CounterKind::PlusOne, 2),
        Permanent::new(BOBBLEHEAD),
        Permanent::new(MOUNTAIN),
    ],
);

const PAID_COUNTERS: &[Scenario] = &[
    // The question comes before any player has priority in the phase (see CR 703.4g).
    Scenario::new(
        "Xenosquirrels raises a main phase's roll of 5 to 6, which visits Information Booth",
    )
    .interaction(&[names::INFORMATION_BOOTH])
    .battlefield(P0, &[names::INFORMATION_BOOTH])
    .permanents(
        P0,
        &[Permanent::new(SQUIRRELS).counters(CounterKind::PlusOne, 2)],
    )
    .library(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
    .rolls(&[5])
    .at(1, P0, TurnStep::Draw)
    .actions(&[
        number(ME, 5),
        UP,
        ME.has_cards(Zone::Hand, 1),
        ME.counters(SQUIRRELS, CounterKind::PlusOne, 1),
    ]),
    SQUIRRELS_AND_DICE
        .titled("Xenosquirrels changes both dice of a roll for a counter each")
        .rolls(&[5, 3])
        .actions(&[
            rolls(ME),
            Resolve,
            ME.deciding(DecisionKind::Mode, 3),
            number(ME, 5),
            UP,
            // The die it changed is no longer offered.
            ME.deciding(DecisionKind::Mode, 2),
            number(ME, 3),
            DOWN,
            ME.controls(TREASURE, 2),
            ME.controls(SQUIRRELS, 0),
        ]),
    SQUIRRELS_AND_DIE
        .titled("Xenosquirrels changes one die once, with a counter to spare")
        .rolls(&[4])
        .actions(&[
            rolls(ME),
            Resolve,
            number(ME, 4),
            UP,
            ME.controls(TREASURE, 0),
            ME.counters(SQUIRRELS, CounterKind::PlusOne, 1),
            ME.pt(SQUIRRELS, 1, 1),
        ]),
    SQUIRRELS_AND_DIE
        .titled("keeping every counter leaves the roll as it was")
        .rolls(&[4])
        .actions(&[
            rolls(ME),
            Resolve,
            DECLINE,
            ME.controls(TREASURE, 1),
            ME.counters(SQUIRRELS, CounterKind::PlusOne, 2),
        ]),
    SQUIRRELS_AND_DIE
        .titled("a 1 on a six-sided die lowered to 0 is an even result")
        .rolls(&[1])
        .actions(&[
            rolls(ME),
            Resolve,
            number(ME, 1),
            DOWN,
            ME.controls(TREASURE, 1),
        ]),
    SQUIRRELS_AND_DICE
        .titled("with one counter Xenosquirrels changes one of two dice")
        .permanents(
            P0,
            &[
                Permanent::new(SQUIRRELS).counters(CounterKind::PlusOne, 1),
                Permanent::new(BOBBLEHEAD),
                Permanent::new(BOBBLEHEAD),
                Permanent::new(MOUNTAIN),
            ],
        )
        .rolls(&[5, 3])
        .actions(&[
            rolls(ME),
            Resolve,
            number(ME, 3),
            UP,
            ME.controls(TREASURE, 1),
            ME.controls(SQUIRRELS, 0),
        ]),
    SQUIRRELS_AND_DIE
        .titled("two 4s are no doubles once one of them is a 5")
        .interaction(&[CELEBR])
        .permanents(
            P0,
            &[
                Permanent::new(SQUIRRELS).counters(CounterKind::PlusOne, 2),
                Permanent::new(CELEBR),
            ],
        )
        .rolls(&[4, 4])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            stack(1),
            Resolve,
            number(ME, 4),
            UP,
            // The other 4 stays.
            DECLINE,
            ME.attacks_with(CELEBR),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            // Lifelink for the 4, and one strike for 3.
            THEM.life(17),
            ME.life(23),
        ]),
    SQUIRRELS_AND_DIE
        .titled("a die rolled to pay a cost can be changed before the cost reads it")
        .interaction(&[GOLEM])
        .permanents(
            P0,
            &[
                Permanent::new(SQUIRRELS).counters(CounterKind::PlusOne, 2),
                Permanent::new(GOLEM),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
            ],
        )
        .rolls(&[3])
        .actions(&[
            ME.activates(GOLEM, 0),
            number(ME, 3),
            UP,
            ME.counters(SQUIRRELS, CounterKind::PlusOne, 1),
            Resolve,
            ME.targets(MOUNTAIN),
            ME.counters(GOLEM, CounterKind::PlusOne, 4),
        ]),
    SQUIRRELS_AND_DIE
        .titled("dice rolled as a creature enters can be changed before it has its counters")
        .interaction(&[HYDRA])
        .hand(P0, &[HYDRA])
        .permanents(
            P0,
            &[
                Permanent::new(SQUIRRELS).counters(CounterKind::PlusOne, 2),
                Permanent::new(FOREST),
                Permanent::new(FOREST),
                Permanent::new(FOREST),
                Permanent::new(FOREST),
                Permanent::new(FOREST),
                Permanent::new(FOREST),
            ],
        )
        .rolls(&[2, 4])
        .actions(&[
            ME.casts(HYDRA),
            ME.x(2),
            Resolve,
            number(ME, 4),
            UP,
            number(ME, 2),
            UP,
            ME.counters(HYDRA, CounterKind::PlusOne, 8),
        ]),
    SQUIRRELS_AND_DIE
        .titled("the lowest roll that Wyll ignores is never offered, and the kept one is")
        .interaction(&[BOBBLEHEAD, WYLL])
        .permanents(
            P0,
            &[
                Permanent::new(SQUIRRELS).counters(CounterKind::PlusOne, 2),
                Permanent::new(WYLL),
                Permanent::new(BOBBLEHEAD),
                Permanent::new(MOUNTAIN),
            ],
        )
        .rolls(&[1, 5])
        .actions(&[
            rolls(ME),
            Resolve,
            ME.deciding(DecisionKind::Mode, 2),
            number(ME, 5),
            UP,
            ME.controls(TREASURE, 1),
            stack(1),
            Resolve,
            ME.counters(WYLL, CounterKind::PlusOne, 1),
        ]),
];

/// `player` has Bamboozling Beeble target `rolling`.
const fn beeble(player: Player, rolling: Player) -> [Action; 3] {
    [
        player.activates(BEEBLE, 1),
        player.targets_player(rolling),
        Resolve,
    ]
}

const ON_ME: [Action; 3] = beeble(ME, ME);
const ON_THEM: [Action; 3] = beeble(ME, THEM);

/// Player 0 can activate Bamboozling Beeble once and roll one d6 twice.
const BEEBLE_AND_DICE: Scenario = Scenario::setup()
    .interaction(&[BOBBLEHEAD])
    .battlefield(P0, &[BEEBLE, BOBBLEHEAD, ISLAND, MOUNTAIN])
    .library(P0, &[ISLAND; 4])
    .library(P1, &[ISLAND; 4]);

const IGNORED: &[Scenario] = &[
    BEEBLE_AND_DICE
        .titled("the higher of two rolls can be the one ignored")
        .rolls(&[2, 5])
        .actions(&[
            ON_ME[0],
            ON_ME[1],
            ON_ME[2],
            rolls(ME),
            Resolve,
            ME.deciding(DecisionKind::Mode, 2),
            number(ME, 5),
            ME.controls(TREASURE, 1),
        ]),
    BEEBLE_AND_DICE
        .titled("the lower of two rolls can be the one ignored")
        .rolls(&[2, 5])
        .actions(&[
            ON_ME[0],
            ON_ME[1],
            ON_ME[2],
            rolls(ME),
            Resolve,
            number(ME, 2),
            ME.controls(TREASURE, 0),
        ]),
    BEEBLE_AND_DICE
        .titled("two rolls that show the same are two choices of a roll to ignore")
        .rolls(&[4, 4])
        .actions(&[
            ON_ME[0],
            ON_ME[1],
            ON_ME[2],
            rolls(ME),
            Resolve,
            ME.deciding(DecisionKind::Mode, 2),
            number(ME, 4),
            ME.controls(TREASURE, 1),
        ]),
    BEEBLE_AND_DICE
        .titled("only the next roll has a die more, however many dice it is")
        .battlefield(
            P0,
            &[BEEBLE, BOBBLEHEAD, BOBBLEHEAD, ISLAND, MOUNTAIN, MOUNTAIN],
        )
        .rolls(&[1, 2, 6, 4, 4])
        .actions(&[
            ON_ME[0],
            ON_ME[1],
            ON_ME[2],
            rolls(ME),
            Resolve,
            ME.deciding(DecisionKind::Mode, 3),
            number(ME, 6),
            ME.controls(TREASURE, 1),
            rolls(ME),
            Resolve,
            ME.controls(TREASURE, 3),
        ]),
    BEEBLE_AND_DICE
        .titled("a player who was not the target rolls no die more")
        .rolls(&[1, 2])
        .actions(&[
            ON_THEM[0],
            ON_THEM[1],
            ON_THEM[2],
            rolls(ME),
            Resolve,
            ME.controls(TREASURE, 0),
        ]),
    BEEBLE_AND_DICE
        .titled("a roll after the turn has no die to ignore")
        .rolls(&[2, 5])
        .actions(&[
            ON_ME[0],
            ON_ME[1],
            ON_ME[2],
            advance_to(3, TurnStep::PrecombatMain),
            rolls(ME),
            Resolve,
            ME.controls(TREASURE, 1),
        ]),
    BEEBLE_AND_DICE
        .titled("Wyll's lowest roll is ignored before Bamboozling Beeble's player chooses")
        .interaction(&[BOBBLEHEAD, WYLL])
        .battlefield(P0, &[BEEBLE, WYLL, BOBBLEHEAD, ISLAND, MOUNTAIN])
        .rolls(&[5, 1, 6])
        .actions(&[
            ON_ME[0],
            ON_ME[1],
            ON_ME[2],
            rolls(ME),
            Resolve,
            ME.deciding(DecisionKind::Mode, 2),
            number(ME, 5),
            ME.controls(TREASURE, 1),
            Resolve,
            ME.counters(WYLL, CounterKind::PlusOne, 1),
        ]),
    BEEBLE_AND_DICE
        .titled("a die rolled for a cost can be ignored as the cost is paid")
        .interaction(&[GOLEM])
        .battlefield(
            P0,
            &[
                BEEBLE, GOLEM, ISLAND, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .rolls(&[8, 2])
        .actions(&[
            ON_ME[0],
            ON_ME[1],
            ON_ME[2],
            ME.activates(GOLEM, 0),
            ME.deciding(DecisionKind::Mode, 2),
            number(ME, 8),
            Resolve,
            ME.targets(ISLAND),
            ME.counters(GOLEM, CounterKind::PlusOne, 2),
        ]),
    BEEBLE_AND_DICE
        .titled("the roll left after one is ignored is the one its player pays to change")
        .interaction(&[BOBBLEHEAD, NIGHT_SHIFT])
        .battlefield(P0, &[BEEBLE, ISLAND])
        .battlefield(P1, &[NIGHT_SHIFT, BOBBLEHEAD, MOUNTAIN])
        .rolls(&[6, 5])
        .actions(&[
            ON_THEM[0],
            ON_THEM[1],
            ON_THEM[2],
            ME.passes(),
            rolls(THEM),
            Resolve,
            number(ME, 6),
            THEM.deciding(DecisionKind::Mode, 2),
            number(THEM, 5),
            number(THEM, 1),
            THEM.life(19),
            THEM.controls(TREASURE, 1),
            stack(1),
            Resolve,
            THEM.controls(ZOMBIE, 1),
        ]),
    Scenario::setup()
        .titled(
            "the third player ignores a roll of the first, and the rest triggers on what is left",
        )
        .interaction(&[BOBBLEHEAD, NIGHT_SHIFT])
        .seats(3)
        .battlefield(P0, &[NIGHT_SHIFT, BOBBLEHEAD, BOBBLEHEAD, MOUNTAIN])
        .battlefield(P2, &[BEEBLE, ISLAND])
        .rolls(&[6, 3, 6])
        .actions(&[
            ME.passes(),
            THIRD.activates(BEEBLE, 1),
            THIRD.targets_player(ME),
            Resolve,
            rolls(ME),
            Resolve,
            THIRD.deciding(DecisionKind::Mode, 3),
            number(THIRD, 6),
            ME.deciding(DecisionKind::Mode, 3),
            DECLINE,
            ME.life(20),
            ME.controls(TREASURE, 1),
            stack(1),
            Resolve,
            ME.controls(ZOMBIE, 1),
        ]),
    Scenario::setup()
        .titled("of two players who each ignore a roll, the one who rolls says who goes first")
        .interaction(&[BOBBLEHEAD])
        .seats(3)
        .battlefield(P0, &[BOBBLEHEAD, MOUNTAIN])
        .battlefield(P1, &[BEEBLE, ISLAND])
        .battlefield(P2, &[BEEBLE, ISLAND])
        .rolls(&[1, 2, 3])
        .actions(&[
            ME.passes(),
            THEM.activates(BEEBLE, 1),
            THEM.targets_player(ME),
            THIRD.activates(BEEBLE, 1),
            THIRD.targets_player(ME),
            Resolve,
            Resolve,
            rolls(ME),
            Resolve,
            ME.chooses_player(THIRD),
            THIRD.deciding(DecisionKind::Mode, 3),
            number(THIRD, 1),
            THEM.deciding(DecisionKind::Mode, 2),
            number(THEM, 3),
            ME.controls(TREASURE, 1),
        ]),
];

/// The rules-library scenarios of each card here, by the card's name.
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (BEEBLE, IGNORED),
    (NIGHT_SHIFT, PAID_LIFE),
    (SQUIRRELS, PAID_COUNTERS),
];
