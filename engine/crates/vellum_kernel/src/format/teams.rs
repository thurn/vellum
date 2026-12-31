//! What [`Format::checked`](super::Format::checked) requires of a format's teams, its starting life totals
//! and who starts, for every number of seats the format allows.
//!
//! Implements: none. It refuses options that contradict each other or the rules they turn on.

use super::{FormatRules, Refusal, StartingLife, StartingPlayer, TeamRules, Teams};
use crate::ids::Seat;

/// Every player begins with a positive life total.
pub(super) const fn check_starting_life(rules: &FormatRules) -> Refusal {
    match rules.starting_life {
        StartingLife::Each(life) => require!(life > 0, "starting life must be positive"),
        StartingLife::BySeat(lives) => {
            let mut seat = 0;
            while seat < rules.seats.max as usize {
                require!(lives[seat] > 0, "starting life must be positive");
                seat += 1;
            }
        }
    }
    Ok(())
}

/// A seat that always starts is dealt in, however few players there are.
pub(super) const fn check_starting_player(rules: &FormatRules) -> Refusal {
    if let StartingPlayer::Seat(seat) = rules.starts {
        require!(
            seat.index() < rules.seats.min as usize,
            "a fixed starting seat must always be dealt in"
        );
    }
    Ok(())
}

/// The teams hold together for every number of seats, and so do the options that depend on them.
pub(super) const fn check(rules: &FormatRules) -> Refusal {
    let Teams::Of(teams) = &rules.teams else {
        return Ok(());
    };
    accept!(check_leaders(teams, rules));
    let mut seats = rules.seats.min as usize;
    while seats <= rules.seats.max as usize {
        accept!(check_numbers(teams, seats));
        if teams.shared_turns || matches!(rules.starts, StartingPlayer::MiddleOfRandomTeam) {
            accept!(check_adjacent(teams, seats));
        }
        if teams.shared_totals {
            accept!(check_totals(teams, &rules.starting_life, seats));
        }
        seats += 1;
    }
    Ok(())
}

/// At most one leader in a team, each always dealt in.
const fn check_leaders(teams: &TeamRules, rules: &FormatRules) -> Refusal {
    let mut led = [false; Seat::MAX];
    let mut seat = 0;
    while seat < rules.seats.max as usize {
        if teams.leaders[seat] {
            require!(
                seat < rules.seats.min as usize,
                "a leader must always be dealt in"
            );
            let team = teams.of_seat[seat] as usize;
            require!(team < Seat::MAX, "teams are numbered from 0 without a gap");
            require!(!led[team], "a team has at most one leader");
            led[team] = true;
        }
        seat += 1;
    }
    Ok(())
}

/// At least two teams among the first `seats` seats, numbered from 0 without a gap.
const fn check_numbers(teams: &TeamRules, seats: usize) -> Refusal {
    let mut present = [false; Seat::MAX];
    let mut seat = 0;
    while seat < seats {
        let team = teams.of_seat[seat] as usize;
        require!(team < Seat::MAX, "teams are numbered from 0 without a gap");
        present[team] = true;
        seat += 1;
    }
    require!(present[0], "teams are numbered from 0 without a gap");
    require!(present[1], "a game between teams has at least two");
    let mut team = 2;
    while team < Seat::MAX {
        require!(
            present[team - 1] || !present[team],
            "teams are numbered from 0 without a gap"
        );
        team += 1;
    }
    Ok(())
}

/// The members of each team sit together among the first `seats` seats (see [CR 805.1]): "It can
/// be used only if the members of each team are sitting in adjacent seats."
///
/// A team may not span the last seat and the first. The first of a team's seats is then its
/// primary player's ([`crate::State::primary`]), and a format can always number its seats so.
///
/// [CR 805.1]: https://yawgatog.com/resources/magic-rules/#R8051
const fn check_adjacent(teams: &TeamRules, seats: usize) -> Refusal {
    let mut seated = [false; Seat::MAX];
    let mut seat = 0;
    while seat < seats {
        let team = teams.of_seat[seat];
        require!(
            !seated[team as usize] || teams.of_seat[seat - 1] == team,
            "the members of each team must sit in adjacent seats"
        );
        seated[team as usize] = true;
        seat += 1;
    }
    Ok(())
}

/// The members of each team among the first `seats` seats begin with the same life total, which
/// they share.
const fn check_totals(teams: &TeamRules, starting: &StartingLife, seats: usize) -> Refusal {
    let StartingLife::BySeat(lives) = starting else {
        return Ok(());
    };
    let mut seat = 1;
    while seat < seats {
        let mut other = 0;
        while other < seat {
            require!(
                teams.of_seat[seat] != teams.of_seat[other] || lives[seat] == lives[other],
                "a team that shares its life total has one starting life total"
            );
            other += 1;
        }
        seat += 1;
    }
    Ok(())
}
