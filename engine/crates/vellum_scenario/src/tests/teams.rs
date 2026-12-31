//! Scenarios of games between teams.

use super::{ISLAND, LAND};
use vellum_engine::{CardTable, TurnStep};
use vellum_scenario::prelude::wins;
use vellum_scenario::{
    Action, Assertion, Json, P0, P1, P2, P3, Scenario, TeamHands, TeamRules, run, setup_source,
    team_wins,
};

static CARDS: CardTable = CardTable::new(&[&LAND, &ISLAND]);

const SHARED_TOTALS: TeamRules = TeamRules {
    of_seat: [0, 0, 1, 1, 0, 0],
    shared_turns: true,
    shared_totals: true,
    leaders: [false; 6],
    hands: TeamHands::All,
    first_team_skips_draw: true,
    deploy_creatures: false,
};

const PAIRS: Scenario =
    Scenario::new("teams")
        .seats(4)
        .teams(SHARED_TOTALS)
        .at(1, P0, TurnStep::PrecombatMain);

const fn life(player: vellum_engine::Seat, life: i16) -> Action {
    Action::assert(Assertion::Life { player, life })
}

#[test]
fn a_shared_total_starts_at_the_first_teammates_life() {
    const SHARED: Scenario = PAIRS.life(P0, 30).life(P2, 7).life(P3, 7).actions(&[
        life(P0, 30),
        life(P1, 30),
        life(P2, 7),
        life(P3, 7),
    ]);
    run(&CARDS, &SHARED).unwrap();
}

#[test]
fn teammates_whose_shared_totals_differ_are_refused() {
    const DIFFERENT: Scenario = PAIRS.life(P0, 30).life(P1, 25);
    let failure = run(&CARDS, &DIFFERENT).unwrap_err().to_string();
    assert!(failure.contains("share a life total"), "{failure}");
}

#[test]
fn a_game_in_progress_has_no_winning_team() {
    const EARLY: Scenario = PAIRS.actions(&[team_wins(vellum_scenario::prelude::Player(P0))]);
    let failure = run(&CARDS, &EARLY).unwrap_err().to_string();
    assert!(failure.contains("in progress"), "{failure}");
    const NOBODY: Scenario = PAIRS.actions(&[wins(vellum_scenario::prelude::Player(P1))]);
    run(&CARDS, &NOBODY).unwrap_err();
}

#[test]
fn a_setup_with_teams_is_written_with_its_options() {
    let json = serde_json::to_string(&Json(&PAIRS)).unwrap();
    assert!(json.contains("\"shared_totals\":true"), "{json}");
    assert!(json.contains("\"hands\":\"All\""), "{json}");
    assert!(setup_source(&PAIRS).contains("hands: TeamHands::All,"));
    let alone = serde_json::to_string(&Json(&Scenario::new("alone"))).unwrap();
    assert!(!alone.contains("teams"), "{alone}");
}
