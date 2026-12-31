//! Games between teams, P0 and P1 against P2 and P3 ([CR 808]). The players have separate turns
//! and life totals, as in Team Commander, except where a scenario says otherwise.
//!
//! [CR 808]: https://yawgatog.com/resources/magic-rules/#R808

use vellum_engine::TurnStep;
use vellum_scenario::{Action, Assertion, P0, P1, P2, P3, Scenario};
use vellum_scenario_types::{Player, Resolve, TeamHands, TeamRules, team_wins};

use crate::names;

const SIZZLE: &str = names::SIZZLE;

const PAIRS: TeamRules = TeamRules {
    of_seat: [0, 0, 1, 1, 0, 0],
    shared_turns: false,
    shared_totals: false,
    leaders: [false; 6],
    hands: TeamHands::All,
    first_team_skips_draw: false,
    deploy_creatures: false,
};

const fn sizzle(name: &'static str, teams: TeamRules) -> Scenario {
    Scenario::new(name)
        .seats(4)
        .teams(teams)
        .at(1, P0, TurnStep::PrecombatMain)
        .hand(P0, &[SIZZLE])
        .battlefield(P0, &[names::MOUNTAIN; 3])
}

const fn life(player: vellum_engine::Seat, life: i16) -> Action {
    Action::assert(Assertion::Life { player, life })
}

/// "Each opponent" leaves out the caster's teammate ([CR 102.3]).
///
/// [CR 102.3]: https://yawgatog.com/resources/magic-rules/#R1023
pub const SIZZLE_SPARES_A_TEAMMATE: &[Scenario] = &[
    sizzle("Sizzle damages each opponent and not the teammate", PAIRS).actions(&[
        Player(P0).casts(SIZZLE),
        Resolve,
        life(P0, 20),
        life(P1, 20),
        life(P2, 17),
        life(P3, 17),
    ]),
    // CR 104.2c: "Each player on the winning team wins the game, even if one or more of those
    // players had previously lost that game."
    sizzle(
        "Sizzle wins the game for a teammate who has already lost",
        PAIRS,
    )
    .life(P1, 0)
    .life(P2, 3)
    .life(P3, 3)
    .actions(&[Player(P0).casts(SIZZLE), Resolve, team_wins(Player(P1))]),
    sizzle(
        "Sizzle spares the teammate where teams share turns",
        TeamRules {
            shared_turns: true,
            ..PAIRS
        },
    )
    .actions(&[
        Player(P0).casts(SIZZLE),
        Resolve,
        life(P1, 20),
        life(P2, 17),
        life(P3, 17),
    ]),
];
