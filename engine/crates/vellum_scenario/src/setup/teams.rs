//! Dealing a scenario's game between teams.

use vellum_engine::{Format, Layout, Seat};

use super::{Failure, setup_failure};
use crate::Scenario;

/// `format` as the scenario plays it: between its teams, where it has them.
pub(super) fn format(scenario: &Scenario, format: Format) -> Result<Format, Failure> {
    Ok(match scenario.setup.teams {
        Some(teams) => format.with_teams(scenario.setup.seats, teams),
        None => format,
    })
}

/// Refuses a layout that can't record teams: only [`vellum_engine::Small`] keeps nothing
/// about who is seated.
fn fits_layout<L: Layout>(scenario: &Scenario) -> Result<(), Failure> {
    if scenario.setup.teams.is_some() && size_of::<L::Seating>() == 0 {
        return Err(setup_failure(
            scenario,
            "a game between teams is dealt in Large".to_owned(),
        ));
    }
    Ok(())
}

/// The life total each seat starts with. Teammates who share one start at the total of the
/// first of them: a teammate left at the format's starting life takes it, and one given
/// another total is refused. So is a layout that can't record the teams.
pub(super) fn lives<L: Layout>(scenario: &Scenario) -> Result<[i16; Seat::MAX], Failure> {
    fits_layout::<L>(scenario)?;
    let players = &scenario.setup.players;
    let mut lives = players.each_ref().map(|player| player.life);
    let Some(teams) = scenario.setup.teams.filter(|teams| teams.shared_totals) else {
        return Ok(lives);
    };
    let unset = scenario.setup.format.starting_life();
    for seat in 0..scenario.setup.players().len() {
        let Some(first) = (0..seat).find(|&other| teams.of_seat[other] == teams.of_seat[seat])
        else {
            continue;
        };
        let life = players[seat].life;
        if life != unset && life != players[first].life {
            return Err(setup_failure(
                scenario,
                format!(
                    "P{first} and P{seat} share a life total, but start at {} and {life}",
                    players[first].life
                ),
            ));
        }
        lives[seat] = players[first].life;
    }
    Ok(lives)
}
