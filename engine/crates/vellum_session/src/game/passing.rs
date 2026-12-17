//! The human's pass on to their next stop, while the session passes their priority for them.

use vellum_engine::{
    DecisionKind, Limits, NextStop, Observation, PlayerSet, Profile, Seat, StepPosition, StepStops,
    StepTarget, Stops, view,
};

use crate::SessionError;
use crate::protocol::{PlayerView, StopsSetting};
use crate::replay::Entry;

use super::{At, Boards, Game, Open, on_board};

/// The human's pass on to their next stop ([`Game::pass_on`]), while the session passes their
/// priority for them.
#[derive(Clone, Copy, Debug)]
pub(super) struct PassingOn {
    /// The turn and step of their next stop, where it ends.
    pub(super) until: StepTarget,
}

impl Game {
    /// The priority stops of the human at `seat`: those the game began with until they
    /// change them ([`Game::set_stops_as`]). Each human seat has its own.
    pub(crate) fn stops_of(&self, seat: Seat) -> StopsSetting {
        self.stops[seat.index()]
    }

    /// Each human seat with its stops, the local human's first.
    pub(super) fn seat_stops(&self) -> Vec<(Seat, StopsSetting)> {
        (self.humans.iter())
            .map(|&seat| (seat, self.stops_of(seat)))
            .collect()
    }

    /// Puts the engine's profile under each human seat's stops. Keeps the candidates of an
    /// open trigger order stable until the player answers it.
    pub(super) fn update_stops_profile(&mut self) {
        let before = self.board.profile();
        let mut profile = with_seat_stops(before, &self.seat_stops());
        if matches!(&self.at, At::Human(_, Open::Decision(d)) if d.kind == DecisionKind::TriggerOrder)
        {
            profile.asks_trigger_order = before.asks_trigger_order;
        }
        self.board.set_profile(profile);
    }

    /// [`Game::set_stops_as`] the local human.
    pub fn set_stops(&mut self, stops: StopsSetting) -> Result<PlayerView, SessionError> {
        self.set_stops_as(self.viewer, stops)
    }

    /// Changes the priority stops of the human at `seat` from the open decision on, whoever
    /// decides it, and returns the local human's view again: each seat's own view shows its
    /// own setting. Each human seat's stops are its own, and change no other seat's.
    pub fn set_stops_as(
        &mut self,
        seat: Seat,
        stops: StopsSetting,
    ) -> Result<PlayerView, SessionError> {
        if self.open().is_none() || !self.humans.contains(&seat) || self.has_left(seat) {
            return Err(SessionError::NotDeciding);
        }
        self.change_stops(seat, stops);
        // Nothing happened since the previous view.
        self.events.clear();
        self.said.clear();
        Ok(self.draw())
    }

    pub(super) fn change_stops(&mut self, seat: Seat, stops: StopsSetting) {
        self.stops[seat.index()] = stops;
        self.update_stops_profile();
        self.replay.log.push(Entry::Stops {
            seat: seat.get(),
            stops,
        });
    }

    /// Begins passing on to the next stop of the human at the open decision, if it can pass
    /// on, and records it. Returns whether it began.
    pub(super) fn start_passing(&mut self) -> bool {
        let At::Human(_, open) = &self.at else {
            return false;
        };
        let seat = self.open_seat(open);
        let Some(until) = self.pass_on_target() else {
            return false;
        };
        self.passing[seat.index()] = Some(PassingOn { until });
        self.replay.log.push(Entry::PassOn { seat: seat.get() });
        true
    }

    /// The turn and step of the human's next stop in a later step, if their open decision is a
    /// priority from which passing would stop them again in this one
    /// ([`crate::protocol::DecisionView::pass_on`]).
    pub(super) fn pass_on_target(&mut self) -> Option<StepTarget> {
        let human = match &self.at {
            At::Human(_, Open::Decision(d))
                if d.kind == DecisionKind::Priority && !self.reviewing() =>
            {
                d.decider
            }
            _ => return None,
        };
        let stops = self.stops_of(human);
        let next = on_board!(&mut self.board, b => {
            let obs = Observation::new(view(&b.state, &self.table, &mut b.scratch), human);
            crate::protocol::pass_on(&self.table, obs, stops)
        })?;
        let turn = self.board.turn().number();
        Some(match next {
            NextStop::Step(_, target) => target,
            NextStop::NextTurn => StepTarget::Standard(StepPosition {
                turn: turn + 1,
                ordinal: 1,
            }),
            NextStop::Resolve | NextStop::CombatDamage => {
                unreachable!("a later step's stop is a step or the next turn")
            }
        })
    }

    /// Whether the session passes `seat`'s priority for them as they pass on to their next
    /// stop ([`Game::pass_on`]): whenever it is short of that stop, through the opponents'
    /// spells, abilities and attacks as well as their own (UI Conventions, "Passing to the end
    /// step"). The human asked for the end step, and a pass button that stopped at each
    /// opponent spell would do no more than "Resolve" beside it. Each human seat passes on
    /// alone: another's pass on never passes theirs.
    pub(super) fn passes_for(&self, seat: Seat) -> bool {
        self.passing[seat.index()]
            .is_some_and(|passing| on_board!(&self.board, b => b.state.before_step(passing.until)))
    }
}

/// `profile` under each human seat's own stops, as [`with_stops`] makes it for one human: with
/// none, every seat plays as an agent does, under a player's budgets. Every seat is asked at
/// the exact stops only where every human is in full control, so that a game of one human
/// plays as it always has; otherwise a human in full control is asked every priority on their
/// own ([`Profile::full_control`]), and the others stop at the smart stops.
pub fn with_seat_stops(profile: Profile, seats: &[(Seat, StopsSetting)]) -> Profile {
    let Some(&(_, first)) = seats.first() else {
        return Profile {
            limits: Limits::PLAYER,
            ..profile
        };
    };
    let all_full = seats.iter().all(|(_, stops)| stops.full_control);
    let mut out = Profile {
        stops: if all_full {
            first.stops()
        } else {
            Stops::Smart
        },
        custom_stops: [StepStops::SMART; Seat::MAX],
        full_control: PlayerSet::NOBODY,
        asks_targets: PlayerSet::NOBODY,
        taps_mana: PlayerSet::NOBODY,
        asks_payment: PlayerSet::NOBODY,
        asks_trigger_order: PlayerSet::NOBODY,
        quiet_pointless: PlayerSet::NOBODY,
        limits: Limits::PLAYER,
        ..profile
    };
    for &(human, stops) in seats {
        human_stops(&mut out, stops, human);
    }
    out
}

/// `profile` under the stops of the humans in `humans`, each with `stops`, as a game begins
/// ([`with_seat_stops`]).
pub fn with_stops_for(profile: Profile, stops: StopsSetting, humans: &[Seat]) -> Profile {
    let seats: Vec<(Seat, StopsSetting)> = humans.iter().map(|&seat| (seat, stops)).collect();
    with_seat_stops(profile, &seats)
}

/// `profile` under the stops of one human at `human` ([`with_seat_stops`]).
pub fn with_stops(profile: Profile, stops: StopsSetting, human: Seat) -> Profile {
    with_seat_stops(profile, &[(human, stops)])
}

/// Sets in `profile` what the human at `human` is asked under their `stops`. Full control
/// asks the human every priority they get, as Arena does, even where the engine would pass
/// for them, and offers every activation; the agents' passes stay silent. Under the smart
/// stops, the human stops in the steps they chose, and an agent in the smart stops' own, as
/// its search plays. An agent is not offered an activation that would do nothing
/// ([`Profile::hides_pointless`]); the human is, but it makes no stop of its own
/// ([`Profile::quiet_pointless`]). Whatever the stops, the human picks each target of their
/// own spells and abilities, even a lone one, so a click never aims a spell for them
/// ([`Profile::asks_targets`]), and may tap their mana sources at priority, floating the mana,
/// as an Arena player clicks a land ([`Profile::taps_mana`]). The game's budgets are a
/// player's ([`Limits::PLAYER`]): a human repeating a loop by hand never runs into a
/// rollout's.
fn human_stops(profile: &mut Profile, stops: StopsSetting, human: Seat) {
    // The human is offered every activation; under the smart stops, those that would do
    // nothing make no stop of their own (Profile::quiet_pointless).
    profile.hides_pointless = profile.hides_pointless.without(human);
    // The human declares each attacker on its own, as Arena asks; an agent may declare a
    // class of interchangeable attackers in one pick (Profile::group_picks).
    profile.group_picks = profile.group_picks.without(human);
    // The human receives priority before each of several identical triggers resolves, as on
    // Arena; an agent passes on the rest once it passed on the first
    // (Profile::passes_identical_triggers).
    profile.passes_identical_triggers = profile.passes_identical_triggers.without(human);
    profile.custom_stops[human.index()] = stops.step_stops();
    profile.asks_targets.insert(human);
    profile.taps_mana.insert(human);
    if stops.full_control {
        profile.full_control.insert(human);
    } else {
        profile.quiet_pointless.insert(human);
    }
    // Full control keeps the decision surface that older saves were recorded with. The
    // standalone switches also expose choices the engine used to settle silently.
    if !stops.full_control && !stops.auto_tap {
        profile.asks_payment.insert(human);
    }
    if !stops.full_control && !stops.auto_order {
        profile.asks_trigger_order.insert(human);
    }
}
