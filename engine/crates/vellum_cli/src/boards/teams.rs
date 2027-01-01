//! Four-seat tables between teams, for the client's checks. On each but the last P0 and P1 are
//! the two seats a person watches from. Most have P0 and P1 against P2 and P3, who share their
//! turns and life totals and see each other's hands.

use vellum_card_names::names::{
    BRAINSTORM, COUNTERSPELL, ELVISH_MYSTIC, FATAL_PUSH, FOREST, GIANT_GROWTH, ISLAND,
    KNIGHT_OF_GRACE, LIGHTNING_BOLT, LLANOWAR_ELVES, MOTHER_OF_RUNES, MOUNTAIN, NATURALIZE, OUST,
    PLAINS, SNAPCASTER_MAGE, SNUFF_OUT, SOUL_WARDEN, SWAMP, SWORDS_TO_PLOWSHARES,
};
use vellum_engine::{DecisionKind, Seat, TurnStep};
use vellum_scenario::{Action, P0, P1, P2, P3, Pick, Scenario, TeamHands, TeamRules};

use super::commander::{
    BLACK, BLACK_HAND, BLUE, BLUE_HAND, GREEN, GREEN_HAND, WHITE, WHITE_HAND,
};
use super::shorthand::choose;

/// Two teams of two who sit together, with one turn and one life total each.
const PAIRS: TeamRules = TeamRules {
    of_seat: [0, 0, 1, 1, 0, 0],
    shared_turns: true,
    shared_totals: true,
    leaders: [false; Seat::MAX],
    hands: TeamHands::All,
    first_team_skips_draw: true,
    deploy_creatures: false,
};

/// P0 alone against the other three, who take their turn together. Each has a life total.
const ONE_AGAINST_THREE: TeamRules = TeamRules {
    of_seat: [0, 1, 1, 1, 1, 1],
    shared_turns: true,
    shared_totals: false,
    leaders: [false; Seat::MAX],
    hands: TeamHands::All,
    first_team_skips_draw: false,
    deploy_creatures: false,
};

/// Two teams of two who sit apart, each player with a turn and a life total, and who see only
/// the hands of teammates beside them, so here of none.
const APART: TeamRules = TeamRules {
    of_seat: [0, 1, 0, 1, 0, 0],
    shared_turns: false,
    shared_totals: false,
    leaders: [false; Seat::MAX],
    hands: TeamHands::Neighbors,
    first_team_skips_draw: false,
    deploy_creatures: false,
};

/// Four seats on `teams` in the middle of a game, each with a board, a hand and a graveyard,
/// in the first seat's precombat main phase.
const fn four(name: &'static str, teams: TeamRules) -> Scenario {
    Scenario::new(name)
        .seats(4)
        .teams(teams)
        .at(5, P0, TurnStep::PrecombatMain)
        .permanents(P0, WHITE)
        .hand(P0, WHITE_HAND)
        .graveyard(P0, &[OUST, SOUL_WARDEN, PLAINS])
        .permanents(P1, BLUE)
        .hand(P1, BLUE_HAND)
        .graveyard(P1, &[BRAINSTORM, SNAPCASTER_MAGE])
        .permanents(P2, GREEN)
        .hand(P2, GREEN_HAND)
        .graveyard(P2, &[GIANT_GROWTH, LLANOWAR_ELVES])
        .permanents(P3, BLACK)
        .hand(P3, BLACK_HAND)
        .graveyard(P3, &[SNUFF_OUT, SWAMP])
}

/// [`four`] on [`PAIRS`], each team with its shared life total.
const fn pairs(name: &'static str) -> Scenario {
    four(name, PAIRS).life(P0, 26).life(P2, 19)
}

/// The black seat's Blood Artist triggers at once, for the green seat's Kalonian Hydra, which
/// is put on the battlefield without its counters. It is aimed at P0.
const DRAIN: Action = Action::answer(P3, DecisionKind::Target, Pick::Player { player: P0 });

/// Mid-game boards between teams.
pub(super) const TEAMS: &[Scenario] = &[
    pairs("teams-main"),
    // The enemy team's turn: its second player casts Fatal Push at the teammate's Snapcaster
    // Mage.
    pairs("teams-enemy-turn")
        .at(6, P2, TurnStep::PrecombatMain)
        .actions(&[
            DRAIN,
            Action::cast(P3, FATAL_PUSH),
            choose(P3, DecisionKind::Target, SNAPCASTER_MAGE),
        ]),
    pairs("teams-hands")
        .hand(
            P0,
            &[
                SWORDS_TO_PLOWSHARES,
                OUST,
                PLAINS,
                PLAINS,
                KNIGHT_OF_GRACE,
                SOUL_WARDEN,
                MOTHER_OF_RUNES,
            ],
        )
        .hand(
            P1,
            &[
                COUNTERSPELL,
                BRAINSTORM,
                ISLAND,
                ISLAND,
                SNAPCASTER_MAGE,
                NATURALIZE,
                FOREST,
            ],
        )
        .hand(
            P2,
            &[
                GIANT_GROWTH,
                NATURALIZE,
                FOREST,
                ELVISH_MYSTIC,
                LLANOWAR_ELVES,
            ],
        ),
    // The teammate's Lightning Bolt takes the last of the enemy team's life.
    pairs("teams-won")
        // Blood Artist gains the enemy team 1 life first.
        .life(P2, 2)
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT, ISLAND])
        .actions(&[
            DRAIN,
            Action::cast(P1, LIGHTNING_BOLT),
            Action::answer(P1, DecisionKind::Target, Pick::Player { player: P2 }),
            Action::Resolve,
        ]),
    // An enemy's Lightning Bolt at the teammate takes the last of the shared life.
    pairs("teams-lost")
        .life(P0, 3)
        .battlefield(P2, &[MOUNTAIN])
        .hand(P2, &[LIGHTNING_BOLT, FOREST])
        .actions(&[
            DRAIN,
            Action::cast(P2, LIGHTNING_BOLT),
            Action::answer(P2, DecisionKind::Target, Pick::Player { player: P1 }),
            Action::Resolve,
        ]),
    four("teams-uneven", ONE_AGAINST_THREE).life(P0, 40),
    four("teams-apart", APART),
];
