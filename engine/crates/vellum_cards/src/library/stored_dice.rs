//! Results of dice stored on a permanent and rolled again ([CR 706.8a], [CR 706.8b]): which results
//! a permanent keeps, which it does not have, and what its size reads. Centaur of Attention.
//!
//! The results of one roll are stored highest first, and an option of the reroll is a result's
//! place among them, from 0.
//!
//! [CR 706.8a]: https://yawgatog.com/resources/magic-rules/#R7068a
//! [CR 706.8b]: https://yawgatog.com/resources/magic-rules/#R7068b

use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const CENTAUR: &str = names::CENTAUR_OF_ATTENTION;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
/// A 2/1 with no abilities.
const VANILLA: &str = props::VANILLA.card;
/// {1}{U}{U}: "Return target spell or nonland permanent an opponent controls to its owner's hand."
const REMOVAL: &str = props::REMOVAL.card;
/// {W}: "Exile target creature you control, then return that card to the battlefield under your
/// control."
const CLOUDSHIFT: &str = names::CLOUDSHIFT;
/// {4}{U}: "Exchange control of two target creatures."
const SWITCHEROO: &str = names::SWITCHEROO;
/// {1}{U}: "Until end of turn, target creature loses all abilities and becomes a blue Frog with base
/// power and toughness 1/1."
const FROG: &str = names::TURN_TO_FROG;
/// {3}{U}: "You may have this creature enter as a copy of any creature on the battlefield."
const CLONE: &str = names::CLONE;
/// {2}{U}: "Choose a creature on the battlefield. Any number of target creatures you control each
/// become a copy of that creature until end of turn."
const RUSH: &str = names::POLYMORPHOUS_RUSH;
/// {1}{U}{U}: "When this enchantment enters, choose two target creatures. For as long as this
/// enchantment remains on the battlefield, exchange the text boxes of those creatures."
const EXCHANGE: &str = names::EXCHANGE_OF_WORDS;
/// "That ability triggers an additional time."
const PANHARMONICON: &str = names::PANHARMONICON;
/// "If you would roll one or more dice, instead roll that many dice plus one and ignore the lowest
/// roll."
const BARBARIAN: &str = names::BARBARIAN_CLASS;
/// "After you roll a die, you may pay 1 life. If you do, increase or decrease the result by 1. Do
/// this only once each turn. Whenever you roll a 6, create a 2/2 black Zombie Employee creature
/// token."
const NIGHT_SHIFT: &str = names::NIGHT_SHIFT_OF_THE_LIVING_DEAD;
const ZOMBIE: &str = "Zombie Employee Token";

/// `player` rerolls the result in `place`.
const fn rerolls(player: Player, place: u64) -> Action {
    player.answers(DecisionKind::Mode, Pick::Number { n: place })
}

/// `player` rerolls no more results.
const fn keeps_the_rest(player: Player) -> Action {
    player.answers(DecisionKind::Mode, Pick::Done)
}

/// Player 0 can cast the Centaur.
const CAST: Scenario = Scenario::setup()
    .hand(P0, &[CENTAUR])
    .battlefield(P0, &[FOREST; 5])
    .library(P0, &[FOREST; 4])
    .library(P1, &[ISLAND; 4]);

/// The combat of player 0's first turn, with the Centaur's ability on the stack.
const COMBAT: Action = advance_to(1, TurnStep::BeginningOfCombat);

const STORED: &[Scenario] = &[
    CAST.titled("two pairs of five results give +2/+2")
        .rolls(&[1, 3, 4, 1, 3])
        .actions(&[
            ME.casts(CENTAUR),
            Resolve,
            ME.pt(CENTAUR, 3, 3),
            stack(1),
            Resolve,
            ME.pt(CENTAUR, 5, 5),
        ]),
    CAST.titled("five results that all differ give +1/+1")
        .rolls(&[1, 2, 3, 4, 5])
        .actions(&[ME.casts(CENTAUR), Resolve, Resolve, ME.pt(CENTAUR, 4, 4)]),
    CAST.titled("one of two results that show the same is rerolled and the other stays")
        .rolls(&[6, 6, 4, 4, 1, 4])
        .actions(&[
            ME.casts(CENTAUR),
            Resolve,
            Resolve,
            ME.pt(CENTAUR, 5, 5),
            COMBAT,
            Resolve,
            ME.deciding(DecisionKind::Mode, 6),
            rerolls(ME, 1),
            ME.deciding(DecisionKind::Mode, 4),
            keeps_the_rest(ME),
            // 6, 4, 4, 4, 1.
            ME.pt(CENTAUR, 6, 6),
        ]),
    CAST.titled("both of two results that show the same are rerolled at one time")
        .rolls(&[6, 6, 4, 2, 1, 4, 4])
        .actions(&[
            ME.casts(CENTAUR),
            Resolve,
            Resolve,
            COMBAT,
            Resolve,
            rerolls(ME, 0),
            rerolls(ME, 1),
            keeps_the_rest(ME),
            ME.pt(CENTAUR, 6, 6),
        ]),
    CAST.titled("all five results are rerolled and none of the old ones counts")
        .rolls(&[6, 6, 6, 6, 6, 1, 2, 3, 4, 5])
        .actions(&[
            ME.casts(CENTAUR),
            Resolve,
            Resolve,
            ME.pt(CENTAUR, 8, 8),
            COMBAT,
            Resolve,
            rerolls(ME, 0),
            rerolls(ME, 1),
            rerolls(ME, 2),
            rerolls(ME, 3),
            rerolls(ME, 4),
            ME.pt(CENTAUR, 4, 4),
        ]),
    CAST.titled("a player who rerolls nothing rolls nothing")
        .battlefield(P0, &[NIGHT_SHIFT, FOREST, FOREST, FOREST, FOREST, FOREST])
        .interaction(&[NIGHT_SHIFT])
        .rolls(&[5, 5, 4, 2, 1, 6])
        .actions(&[
            ME.casts(CENTAUR),
            Resolve,
            Resolve,
            keeps_the_rest(ME),
            ME.pt(CENTAUR, 5, 5),
            COMBAT,
            Resolve,
            keeps_the_rest(ME),
            stack(0),
            ME.pt(CENTAUR, 5, 5),
            ME.controls(ZOMBIE, 0),
        ]),
    CAST.titled("a result kept on one turn can be rerolled on the next")
        .rolls(&[6, 6, 4, 2, 1, 6, 6])
        .actions(&[
            ME.casts(CENTAUR),
            Resolve,
            Resolve,
            COMBAT,
            Resolve,
            rerolls(ME, 4),
            ME.pt(CENTAUR, 6, 6),
            advance_to(3, TurnStep::BeginningOfCombat),
            Resolve,
            rerolls(ME, 3),
            keeps_the_rest(ME),
            // 6, 6, 4, 6, 6.
            ME.pt(CENTAUR, 7, 7),
        ]),
    CAST.titled("an ability that triggers twice stores ten results")
        .interaction(&[PANHARMONICON])
        .battlefield(P0, &[PANHARMONICON, FOREST, FOREST, FOREST, FOREST, FOREST])
        .rolls(&[6, 6, 6, 2, 1, 6, 6, 5, 4, 3])
        .actions(&[
            ME.casts(CENTAUR),
            Resolve,
            stack(2),
            Resolve,
            ME.pt(CENTAUR, 6, 6),
            Resolve,
            ME.pt(CENTAUR, 8, 8),
            COMBAT,
            Resolve,
            ME.deciding(DecisionKind::Mode, 11),
            keeps_the_rest(ME),
        ]),
    CAST.titled("a die that is ignored is not stored")
        .interaction(&[BARBARIAN])
        .battlefield(P0, &[BARBARIAN, FOREST, FOREST, FOREST, FOREST, FOREST])
        .rolls(&[1, 1, 3, 4, 5, 6])
        .actions(&[
            ME.casts(CENTAUR),
            Resolve,
            Resolve,
            // 6, 5, 4, 3, 1.
            ME.pt(CENTAUR, 4, 4),
        ]),
    CAST.titled("the result stored is the one its player paid to change")
        .interaction(&[NIGHT_SHIFT])
        .battlefield(P0, &[NIGHT_SHIFT, FOREST, FOREST, FOREST, FOREST, FOREST])
        .rolls(&[5, 5, 4, 2, 1])
        .actions(&[
            ME.casts(CENTAUR),
            Resolve,
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 4 }),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            ME.life(19),
            ME.pt(CENTAUR, 6, 6),
        ]),
    CAST.titled("a result past the highest face of its die is stored as it is")
        .interaction(&[NIGHT_SHIFT])
        .battlefield(P0, &[NIGHT_SHIFT, FOREST, FOREST, FOREST, FOREST, FOREST])
        .rolls(&[6, 6, 4, 2, 1])
        .actions(&[
            ME.casts(CENTAUR),
            Resolve,
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 6 }),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            // 7, 6, 4, 2, 1.
            ME.pt(CENTAUR, 4, 4),
        ]),
];

const KEPT_OR_LOST: &[Scenario] = &[
    CAST.titled("the dice are rolled once the Centaur has left, and stored on nothing")
        .interaction(&[NIGHT_SHIFT])
        .battlefield(P0, &[NIGHT_SHIFT, FOREST, FOREST, FOREST, FOREST, FOREST])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND])
        .hand(P1, &[REMOVAL])
        .rolls(&[6, 1, 2, 3, 4])
        .actions(&[
            ME.casts(CENTAUR),
            Resolve,
            ME.passes(),
            THEM.casts(REMOVAL),
            THEM.targets(CENTAUR),
            Resolve,
            ME.controls(CENTAUR, 0),
            Resolve,
            keeps_the_rest(ME),
            stack(1),
            Resolve,
            ME.controls(ZOMBIE, 1),
        ]),
    CAST.titled("a Centaur that returns has only the results it stores itself")
        .interaction(&[CLOUDSHIFT])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, PLAINS])
        .hand(P0, &[CENTAUR, CLOUDSHIFT])
        .rolls(&[6, 6, 6, 6, 6, 3, 3, 2, 1, 4, 3])
        .actions(&[
            ME.casts(CENTAUR),
            Resolve,
            Resolve,
            ME.pt(CENTAUR, 8, 8),
            ME.casts(CLOUDSHIFT),
            Resolve,
            ME.pt(CENTAUR, 3, 3),
            Resolve,
            ME.pt(CENTAUR, 5, 5),
            COMBAT,
            Resolve,
            ME.deciding(DecisionKind::Mode, 6),
            // The 4 of 4, 3, 3, 2, 1.
            rerolls(ME, 0),
            keeps_the_rest(ME),
            ME.pt(CENTAUR, 6, 6),
        ]),
    CAST.titled("the ability of the Centaur that left stores nothing on the one that returned")
        .interaction(&[CLOUDSHIFT])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, PLAINS])
        .hand(P0, &[CENTAUR, CLOUDSHIFT])
        .rolls(&[1, 2, 3, 4, 5, 6, 6, 6, 6, 6])
        .actions(&[
            ME.casts(CENTAUR),
            Resolve,
            ME.casts(CLOUDSHIFT),
            Resolve,
            stack(2),
            Resolve,
            ME.pt(CENTAUR, 4, 4),
            Resolve,
            ME.pt(CENTAUR, 4, 4),
        ]),
    CAST.titled("a player who takes control of the Centaur rerolls the results it has")
        .interaction(&[SWITCHEROO])
        .battlefield(
            P0,
            &[
                FOREST, FOREST, FOREST, FOREST, FOREST, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .battlefield(P1, &[VANILLA])
        .hand(P0, &[CENTAUR, SWITCHEROO])
        .rolls(&[5, 5, 5, 2, 1, 5, 5])
        .actions(&[
            ME.casts(CENTAUR),
            Resolve,
            Resolve,
            ME.pt(CENTAUR, 6, 6),
            ME.casts(SWITCHEROO),
            ME.targets(CENTAUR),
            Resolve,
            THEM.pt(CENTAUR, 6, 6),
            advance_to(2, TurnStep::BeginningOfCombat),
            Resolve,
            THEM.deciding(DecisionKind::Mode, 6),
            rerolls(THEM, 3),
            rerolls(THEM, 4),
            THEM.pt(CENTAUR, 8, 8),
        ]),
    CAST.titled("a Centaur that lost its abilities still has its results when they return")
        .interaction(&[FROG])
        .battlefield(
            P0,
            &[FOREST, FOREST, FOREST, FOREST, FOREST, ISLAND, ISLAND],
        )
        .hand(P0, &[CENTAUR, FROG])
        .rolls(&[5, 5, 5, 2, 1])
        .actions(&[
            ME.casts(CENTAUR),
            Resolve,
            Resolve,
            ME.casts(FROG),
            Resolve,
            ME.pt(CENTAUR, 1, 1),
            COMBAT,
            stack(0),
            advance_to(2, TurnStep::PrecombatMain),
            ME.pt(CENTAUR, 6, 6),
        ]),
    CAST.titled("a creature with the Centaur's text box has no results to count")
        .interaction(&[EXCHANGE])
        .battlefield(
            P0,
            &[
                VANILLA, FOREST, FOREST, FOREST, FOREST, FOREST, ISLAND, ISLAND, ISLAND,
            ],
        )
        .hand(P0, &[CENTAUR, EXCHANGE])
        .rolls(&[5, 5, 5, 2, 1])
        .actions(&[
            ME.casts(CENTAUR),
            Resolve,
            Resolve,
            ME.pt(CENTAUR, 6, 6),
            ME.casts(EXCHANGE),
            Resolve,
            ME.targets(CENTAUR),
            Resolve,
            ME.pt(CENTAUR, 3, 3),
            ME.pt(VANILLA, 2, 1),
        ]),
    CAST.titled("a creature that enters as a copy stores results of its own")
        .interaction(&[CLONE])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P1, &[CLONE])
        .rolls(&[6, 6, 6, 6, 6, 1, 2, 3, 4, 5])
        .actions(&[
            ME.casts(CENTAUR),
            Resolve,
            Resolve,
            COMBAT,
            Resolve,
            keeps_the_rest(ME),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(CLONE),
            Resolve,
            THEM.picks_up_to(CENTAUR),
            THEM.pt(CENTAUR, 3, 3),
            Resolve,
            THEM.pt(CENTAUR, 4, 4),
            ME.pt(CENTAUR, 8, 8),
        ]),
    CAST.titled("a creature that becomes a copy has no stored results")
        .interaction(&[RUSH])
        .battlefield(
            P0,
            &[
                VANILLA, FOREST, FOREST, FOREST, FOREST, FOREST, ISLAND, ISLAND, ISLAND,
            ],
        )
        .hand(P0, &[CENTAUR, RUSH])
        .rolls(&[6, 6, 6, 6, 6])
        .actions(&[
            ME.casts(CENTAUR),
            Resolve,
            Resolve,
            ME.pt(CENTAUR, 8, 8),
            ME.casts(RUSH),
            ME.target_count(1),
            ME.targets(VANILLA),
            Resolve,
            ME.picks(CENTAUR),
            ME.controls(CENTAUR, 2),
            // The first of the two is the one that became a copy.
            ME.pt(CENTAUR, 3, 3),
        ]),
];

/// The rules-library scenarios of each card here, by the card's name.
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(CENTAUR, STORED), (CENTAUR, KEPT_OR_LOST)];
