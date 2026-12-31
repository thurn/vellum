//! Dice that the player who rolled them pays to roll again ([CR 706.2b]), and what triggers once for
//! each die of a number. Monitor Monitor, Complaints Clerk and Dee Kay, Finder of the Lost.
//!
//! [CR 706.2b]: https://yawgatog.com/resources/magic-rules/#R7062b

use vellum_card::AttractionPrint;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::names;

const MONITOR: &str = names::MONITOR_MONITOR;
const CLERK: &str = names::COMPLAINTS_CLERK;
const DEE_KAY: &str = names::DEE_KAY_FINDER_OF_THE_LOST;
/// "{1}, {T}: Roll X six-sided dice, where X is the number of Bobbleheads you control. Create a tapped
/// Treasure token for each even result."
const BOBBLEHEAD: &str = names::LUCK_BOBBLEHEAD;
/// "{1}: The next time target player would roll one or more dice this turn, instead they roll that many
/// dice plus one and you choose one of those rolls to ignore."
const BEEBLE: &str = names::BAMBOOZLING_BEEBLE;
/// "After you roll a die, you may pay 1 life. If you do, increase or decrease the result by 1."
const NIGHT_SHIFT: &str = names::NIGHT_SHIFT_OF_THE_LIVING_DEAD;
/// "If you would roll one or more dice, instead roll that many dice plus one and ignore the lowest
/// roll."
const WYLL: &str = names::WYLL_BLADE_OF_FRONTIERS;
/// "{6}, Roll a d8: Monstrosity X, where X is the result."
const GOLEM: &str = names::CLAY_GOLEM;
/// "When this creature enters, roll to visit your Attractions."
const CUTTER: &str = names::LINE_CUTTER;
const BOOTH: &str = names::INFORMATION_BOOTH;
/// The printing of Information Booth with 2 and 6 lit up.
const BOOTH_TWO: AttractionPrint = AttractionPrint(49);
const STEP: &str = names::STEP_RIGHT_UP;
const BEARS: &str = names::GRIZZLY_BEARS;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;
const CLOWN: &str = "Clown Robot Token";
const TREASURE: &str = "Treasure Token";

/// `player` takes the option that shows `n`.
const fn die(player: Player, n: u64) -> Action {
    player.answers(DecisionKind::Mode, Pick::Number { n })
}

/// `player` takes no more dice: they pay for those they took, or decline.
const fn end(player: Player) -> Action {
    player.answers(DecisionKind::Mode, Pick::Done)
}

/// `player` rolls as many d6 as they have Bobbleheads.
const fn rolls(player: Player) -> Action {
    player.activates(BOBBLEHEAD, 1)
}

/// Player 0 can roll two d6 at a time, twice, and pay for a reroll of each.
const TWO_DICE: Scenario = Scenario::setup()
    .interaction(&[BOBBLEHEAD, CLERK])
    .battlefield(
        P0,
        &[
            MONITOR, CLERK, BOBBLEHEAD, BOBBLEHEAD, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
        ],
    )
    .library(P0, &[ISLAND; 4])
    .library(P1, &[ISLAND; 4]);

const REROLLS: &[Scenario] = &[
    TWO_DICE
        .titled("one payment rolls both dice again, and only what they come up as last counts")
        .rolls(&[1, 1, 4, 6])
        .actions(&[
            rolls(ME),
            Resolve,
            ME.deciding(DecisionKind::Mode, 2),
            die(ME, 1),
            ME.deciding(DecisionKind::Mode, 2),
            die(ME, 1),
            ME.tapped(MOUNTAIN, 2),
            ME.controls(TREASURE, 2),
            stack(0),
            ME.controls(CLOWN, 0),
        ]),
    TWO_DICE
        .titled("one of two dice is rolled again and the other stays")
        .rolls(&[1, 3, 1])
        .actions(&[
            rolls(ME),
            Resolve,
            ME.deciding(DecisionKind::Mode, 3),
            die(ME, 3),
            end(ME),
            ME.tapped(MOUNTAIN, 2),
            ME.controls(TREASURE, 0),
            stack(2),
            Resolve,
            Resolve,
            ME.controls(CLOWN, 2),
        ]),
    TWO_DICE
        .titled("declining pays nothing and leaves Monitor Monitor for the next roll of the turn")
        .rolls(&[2, 3, 3, 5, 6])
        .actions(&[
            rolls(ME),
            Resolve,
            end(ME),
            ME.tapped(MOUNTAIN, 1),
            ME.controls(TREASURE, 1),
            rolls(ME),
            Resolve,
            die(ME, 5),
            end(ME),
            ME.tapped(MOUNTAIN, 3),
            ME.controls(TREASURE, 2),
        ]),
    TWO_DICE
        .titled("Monitor Monitor rolls dice again once each turn")
        .rolls(&[3, 3, 5, 5, 3, 3, 3, 2])
        .actions(&[
            rolls(ME),
            Resolve,
            die(ME, 3),
            end(ME),
            rolls(ME),
            Resolve,
            ME.controls(TREASURE, 0),
            ME.tapped(MOUNTAIN, 3),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            rolls(ME),
            Resolve,
            die(ME, 3),
            end(ME),
            ME.controls(TREASURE, 1),
        ]),
    TWO_DICE
        .titled("each of two Monitor Monitors can roll the same die again")
        .battlefield(
            P0,
            &[
                MONITOR, MONITOR, CLERK, BOBBLEHEAD, BOBBLEHEAD, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .rolls(&[1, 3, 1, 2])
        .actions(&[
            rolls(ME),
            Resolve,
            ME.chooses(DecisionKind::ChooseObject, MONITOR),
            die(ME, 1),
            end(ME),
            die(ME, 1),
            end(ME),
            ME.tapped(MOUNTAIN, 3),
            ME.controls(TREASURE, 1),
            stack(0),
        ]),
    Scenario::setup()
        .titled("a player with no mana left is not asked to roll again")
        .interaction(&[BOBBLEHEAD])
        .battlefield(P0, &[MONITOR, BOBBLEHEAD, MOUNTAIN])
        .rolls(&[3])
        .actions(&[rolls(ME), Resolve, stack(0), ME.controls(TREASURE, 0)]),
    Scenario::setup()
        .titled("Monitor Monitor does nothing for an opponent's dice")
        .interaction(&[BOBBLEHEAD])
        .battlefield(P0, &[MONITOR, BOBBLEHEAD, MOUNTAIN])
        .battlefield(P1, &[BOBBLEHEAD, MOUNTAIN, MOUNTAIN])
        .rolls(&[3])
        .actions(&[
            ME.passes(),
            rolls(THEM),
            Resolve,
            THEM.tapped(BOBBLEHEAD, 1),
            THEM.controls(TREASURE, 0),
        ]),
    Scenario::setup()
        .titled("dice are rolled again before a result is changed")
        .interaction(&[BOBBLEHEAD, NIGHT_SHIFT])
        .battlefield(P0, &[MONITOR, NIGHT_SHIFT, BOBBLEHEAD, MOUNTAIN, MOUNTAIN])
        .rolls(&[2, 5])
        .actions(&[
            rolls(ME),
            Resolve,
            die(ME, 2),
            // Night Shift of the Living Dead's own two questions.
            die(ME, 5),
            die(ME, 1),
            ME.life(19),
            ME.controls(TREASURE, 1),
            stack(1),
            Resolve,
            ME.controls("Zombie Employee Token", 1),
        ]),
    Scenario::setup()
        .titled("a lowest roll that is ignored can't be rolled again")
        .interaction(&[BOBBLEHEAD, WYLL])
        .battlefield(P0, &[MONITOR, WYLL, BOBBLEHEAD, MOUNTAIN, MOUNTAIN])
        .rolls(&[1, 4])
        .actions(&[
            rolls(ME),
            Resolve,
            ME.deciding(DecisionKind::Mode, 2),
            end(ME),
            ME.tapped(MOUNTAIN, 1),
            ME.controls(TREASURE, 1),
            Resolve,
            ME.counters(WYLL, vellum_card::CounterKind::PlusOne, 1),
        ]),
    Scenario::setup()
        .titled("a die rolled for a cost can be rolled again as the cost is paid")
        .interaction(&[GOLEM])
        .battlefield(
            P0,
            &[
                MONITOR, GOLEM, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .rolls(&[1, 5])
        .actions(&[
            ME.activates(GOLEM, 0),
            die(ME, 1),
            ME.tapped(MOUNTAIN, 7),
            Resolve,
            ME.counters(GOLEM, vellum_card::CounterKind::PlusOne, 5),
        ]),
    Scenario::setup()
        .titled("a roll to visit Attractions is compared with them once it is rolled again")
        .interaction(&[STEP, BOOTH, CUTTER])
        .attractions(P0, &[BOOTH_TWO])
        .battlefield(
            P0,
            &[
                MONITOR, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP,
            ],
        )
        .library(P0, &[ISLAND; 4])
        .hand(P0, &[STEP, CUTTER])
        .rolls(&[1, 2])
        .actions(&[
            ME.casts(STEP),
            Resolve,
            ME.controls(BOOTH, 1),
            ME.casts(CUTTER),
            Resolve,
            Resolve,
            die(ME, 1),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
];

const CLOWNS: &[Scenario] = &[
    TWO_DICE
        .titled("Complaints Clerk makes a Clown Robot for each 1")
        .interaction(&[BOBBLEHEAD])
        .battlefield(P0, &[CLERK, BOBBLEHEAD, BOBBLEHEAD, MOUNTAIN])
        .rolls(&[1, 1])
        .actions(&[
            rolls(ME),
            Resolve,
            stack(2),
            Resolve,
            Resolve,
            ME.controls(CLOWN, 2),
        ]),
    Scenario::setup()
        .titled("a 1 that another player has ignored makes no Clown Robot")
        .interaction(&[BOBBLEHEAD, BEEBLE])
        .battlefield(P0, &[BEEBLE, ISLAND])
        .battlefield(P1, &[CLERK, BOBBLEHEAD, MOUNTAIN])
        .rolls(&[1, 1])
        .actions(&[
            ME.activates(BEEBLE, 1),
            ME.targets_player(THEM),
            Resolve,
            ME.passes(),
            rolls(THEM),
            Resolve,
            ME.deciding(DecisionKind::Mode, 2),
            die(ME, 1),
            stack(1),
            Resolve,
            THEM.controls(CLOWN, 1),
        ]),
    Scenario::setup()
        .titled("the player who rolled can roll again only what another player left")
        .interaction(&[BOBBLEHEAD, BEEBLE, MONITOR])
        .battlefield(P0, &[BEEBLE, ISLAND])
        .battlefield(P1, &[CLERK, MONITOR, BOBBLEHEAD, MOUNTAIN, MOUNTAIN])
        .rolls(&[6, 1, 1])
        .actions(&[
            ME.activates(BEEBLE, 1),
            ME.targets_player(THEM),
            Resolve,
            ME.passes(),
            rolls(THEM),
            Resolve,
            die(ME, 6),
            THEM.deciding(DecisionKind::Mode, 2),
            die(THEM, 1),
            stack(1),
            Resolve,
            THEM.controls(CLOWN, 1),
            THEM.controls(TREASURE, 0),
        ]),
    Scenario::setup()
        .titled("an opponent's 1 makes no Clown Robot")
        .interaction(&[BOBBLEHEAD])
        .battlefield(P0, &[CLERK, BOBBLEHEAD, MOUNTAIN])
        .battlefield(P1, &[BOBBLEHEAD, MOUNTAIN])
        .rolls(&[1])
        .actions(&[
            ME.passes(),
            rolls(THEM),
            Resolve,
            THEM.tapped(BOBBLEHEAD, 1),
            ME.controls(CLOWN, 0),
        ]),
];

const FOUND: &[Scenario] = &[
    Scenario::setup()
        .titled("Dee Kay's 2 takes 1 life from each of two opponents and gives 1")
        .interaction(&[BOBBLEHEAD])
        .seats(3)
        .battlefield(P0, &[DEE_KAY, BOBBLEHEAD, MOUNTAIN])
        .rolls(&[2])
        .actions(&[
            rolls(ME),
            Resolve,
            Resolve,
            ME.life(21),
            THEM.life(19),
            Player(P2).life(19),
        ]),
    Scenario::setup()
        .titled("Dee Kay's 4 taps an untapped creature")
        .interaction(&[BOBBLEHEAD])
        .battlefield(P0, &[DEE_KAY, BOBBLEHEAD, MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .rolls(&[4])
        .actions(&[
            rolls(ME),
            Resolve,
            ME.targets(BEARS),
            Resolve,
            ME.yes(),
            THEM.tapped(BEARS, 1),
        ]),
    Scenario::setup()
        .titled("Dee Kay's 4 untaps a tapped artifact")
        .interaction(&[BOBBLEHEAD])
        .battlefield(P0, &[DEE_KAY, BOBBLEHEAD, MOUNTAIN])
        .rolls(&[4])
        .actions(&[
            rolls(ME),
            Resolve,
            ME.targets(BOBBLEHEAD),
            Resolve,
            ME.yes(),
            ME.tapped(BOBBLEHEAD, 0),
        ]),
    Scenario::setup()
        .titled("Dee Kay's 4 may leave its target as it is")
        .interaction(&[BOBBLEHEAD])
        .battlefield(P0, &[DEE_KAY, BOBBLEHEAD, MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .rolls(&[4])
        .actions(&[
            rolls(ME),
            Resolve,
            ME.targets(BEARS),
            Resolve,
            ME.no(),
            THEM.tapped(BEARS, 0),
        ]),
    Scenario::setup()
        .titled("Dee Kay's 6 returns a creature card from its controller's graveyard")
        .interaction(&[BOBBLEHEAD])
        .battlefield(P0, &[DEE_KAY, BOBBLEHEAD, MOUNTAIN])
        .graveyard(P0, &[BEARS, ISLAND])
        .graveyard(P1, &[BEARS])
        .rolls(&[6])
        .actions(&[
            rolls(ME),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, BEARS, 1),
            ME.has(Zone::Graveyard, ISLAND, 1),
        ]),
    Scenario::setup()
        .titled("a 2 that is rolled again into a 5 does nothing for Dee Kay")
        .interaction(&[BOBBLEHEAD, MONITOR])
        .battlefield(P0, &[DEE_KAY, MONITOR, BOBBLEHEAD, MOUNTAIN, MOUNTAIN])
        .rolls(&[2, 5])
        .actions(&[
            rolls(ME),
            Resolve,
            die(ME, 2),
            stack(0),
            ME.life(20),
            THEM.life(20),
        ]),
];

/// The rules-library scenarios of each card here, by the card's name.
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(MONITOR, REROLLS), (CLERK, CLOWNS), (DEE_KAY, FOUND)];
