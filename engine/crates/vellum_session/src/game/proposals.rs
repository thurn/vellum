//! A shortcut proposal while the other players answer it ([CR 733.2b]): "Each other player, in
//! turn order starting after the player who suggested the shortcut, may either accept the
//! proposed sequence, or shorten it by naming a place where they will make a game choice
//! that's different than what's been proposed."
//!
//! An agent answers through [`run::respond`]. Every other human is asked in turn
//! ([`Open::Proposal`]), even one who could only pass, since accepting or shortening a
//! proposal is not a priority: they see [`Status::Proposed`], and answer
//! through [`Game::respond_shortcut`], while the proposer sees [`Status::AwaitingResponses`]
//! and may withdraw it ([`Game::cancel_proposal`]), which gives them back the same priority.
//! Once every player has answered, the run starts ([`Game::start_shortcut`]).
//!
//! An agent proposes at its priority in a game with a human seat, before it is asked to
//! decide ([`Game::agent_proposes`]), through the same path.
//!
//! [CR 733.2b]: https://yawgatog.com/resources/magic-rules/#R7332b

use serde_json::json;
use vellum_card::ShortcutOutcome;
use vellum_engine::{Decision, DecisionKind, Large, Relayout, Seat};
use vellum_search::shortcut::{self as run, MOST_ITERATIONS, Plan, Proposal, Response, Trial};

use super::shortcut::{Proposed, trial_count};
use super::{At, Boards, Game, Open, OpenDecision, on_board};
use crate::protocol::{ProposalView, ShortcutResponse, Status};
use crate::save::Responded;
use crate::{SessionError, journal};

/// Where an agent's proposals come from in place of [`run::propose`]: a test's stub, given the
/// proposing seat.
pub type AgentProposals = Box<dyn FnMut(Seat) -> Option<Proposal> + Send>;

/// One other player's part in a proposal.
struct Answer {
    seat: Seat,
    /// What [`run::respond`] says for the seat, its answer if no human gives one.
    agent: ShortcutResponse,
    /// Its answer, once given.
    given: Option<ShortcutResponse>,
}

/// The proposal waiting on answers, as [`OpenDecision::respond`] and
/// [`OpenDecision::withdraw`] check a command against it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct OpenProposal {
    /// Its number ([`ProposalView::proposal`]).
    number: u32,
    proposer: Seat,
}

/// A proposal waiting on the humans' answers.
pub(crate) struct Pending {
    number: u32,
    proposed: Proposed,
    /// Each other player in turn order after the proposer. The first without an answer is
    /// asked now.
    answers: Vec<Answer>,
    /// The proposer's priority, where the run starts or the proposer goes on if they withdraw.
    back: At,
}

impl OpenDecision {
    /// Checks that `seat`, which this decision asks, may answer proposal `proposal`.
    pub fn respond(self, seat: Seat, proposal: u32) -> Result<(), SessionError> {
        match self.proposal {
            Some(open) if open.number == proposal && self.decider == Some(seat) => Ok(()),
            _ => Err(SessionError::NoProposal { proposal }),
        }
    }

    /// Checks that `seat` proposed proposal `proposal`, which waits on answers, and may
    /// withdraw it.
    pub fn withdraw(self, seat: Seat, proposal: u32) -> Result<(), SessionError> {
        match self.proposal {
            Some(open) if open.number == proposal && open.proposer == seat => Ok(()),
            _ => Err(SessionError::NoProposal { proposal }),
        }
    }
}

impl super::shortcut::Shortcuts {
    /// The proposal waiting on answers, if any.
    pub(super) fn open_proposal(&self) -> Option<OpenProposal> {
        (self.pending.as_ref()).map(|pending| OpenProposal {
            number: pending.number,
            proposer: pending.proposed.proposer,
        })
    }
}

impl Game {
    /// Has `stub` make the agents' shortcut proposals in place of [`run::propose`], for tests.
    #[doc(hidden)]
    pub fn stub_agent_proposals(&mut self, stub: AgentProposals) {
        self.shortcuts.stub = Some(stub);
    }

    /// Puts `proposed`, whose trial run is `trial`, to the other players at the proposer's
    /// priority, where the game stands. Each answers in turn order after the proposer
    /// ([CR 733.2b]: "Each other player, in turn order starting after the player who suggested
    /// the shortcut, may either accept the proposed sequence, or shorten it"). An agent answers
    /// at once through [`run::respond`]; each human is asked. The run starts once all have
    /// answered.
    ///
    /// [CR 733.2b]: https://yawgatog.com/resources/magic-rules/#R7332b
    pub(super) fn put_proposal(&mut self, proposed: Proposed, trial: Trial) {
        let from = proposed.proposer;
        let others: Vec<Seat> = on_board!(&self.board, b => (b.state)
            .players_in_turn_order_from(from, b.state.opponents_of(from))
            .collect());
        let answers = (others.into_iter())
            .map(|seat| {
                let agent = match run::respond(&trial, seat) {
                    Response::Accept => ShortcutResponse::Accept,
                    Response::RespondAt(n) => ShortcutResponse::RespondAt(n),
                };
                let given = (!self.human_decides(seat)).then_some(agent);
                Answer { seat, agent, given }
            })
            .collect();
        self.shortcuts.proposals += 1;
        self.shortcuts.pending = Some(Pending {
            number: self.shortcuts.proposals,
            proposed,
            answers,
            back: self.at.clone(),
        });
        self.ask_next();
    }

    /// Asks the next player who has not answered the pending proposal, or starts its run once
    /// every player has. A seat handed to the agent since the proposal was made is answered
    /// as the agent answers.
    fn ask_next(&mut self) {
        let handed = |game: &Game, seat: Seat| !game.human_decides(seat);
        loop {
            let Some(pending) = &self.shortcuts.pending else {
                return;
            };
            let Some(&Answer { seat, agent, .. }) =
                (pending.answers.iter()).find(|a| a.given.is_none())
            else {
                break;
            };
            if !handed(self, seat) {
                self.seq += 1;
                self.at = At::Human(self.decision_id(), Open::Proposal(seat));
                return;
            }
            self.give_answer(seat, agent);
        }
        let Some(Pending {
            mut proposed,
            answers,
            back,
            ..
        }) = self.shortcuts.pending.take()
        else {
            return;
        };
        proposed.responses = (answers.into_iter())
            .filter_map(|answer| {
                Some(Responded {
                    seat: answer.seat.get(),
                    response: answer.given?,
                })
            })
            .collect();
        let d = proposer_decision(&back);
        self.at = back;
        self.start_shortcut(&d, proposed);
    }

    /// The human at `seat` answers the proposal they are asked ([CR 733.2b]: "may either
    /// accept the proposed sequence, or shorten it by naming a place where they will make a
    /// game choice that's different than what's been proposed"). An iteration is named from 1
    /// to the count, or to [`MOST_ITERATIONS`] for a loop that runs until the game ends; one
    /// outside that is taken as the nearest within it. The next player is asked, or the run
    /// starts.
    ///
    /// # Errors
    ///
    /// [`SessionError::NotDeciding`] where no proposal asks `seat`.
    ///
    /// [CR 733.2b]: https://yawgatog.com/resources/magic-rules/#R7332b
    pub fn respond_shortcut(
        &mut self,
        seat: Seat,
        response: ShortcutResponse,
    ) -> Result<(), SessionError> {
        let asked = matches!(self.at, At::Human(_, Open::Proposal(asked)) if asked == seat);
        let Some(proposed) = (self.shortcuts.pending.as_ref())
            .filter(|_| asked)
            .map(|p| &p.proposed)
        else {
            return Err(SessionError::NotDeciding);
        };
        let most = match self.shortcuts.kept(proposed.index).outcome {
            ShortcutOutcome::Win => MOST_ITERATIONS,
            ShortcutOutcome::Times { .. } => proposed.count.unwrap_or(1),
        };
        let response = match response {
            ShortcutResponse::Accept => ShortcutResponse::Accept,
            ShortcutResponse::RespondAt(n) => ShortcutResponse::RespondAt(n.clamp(1, most)),
        };
        self.give_answer(seat, response);
        journal::info(
            "session",
            "shortcut answered",
            json!({ "session": self.session.0, "seat": seat.get(), "response": response }),
        );
        self.ask_next();
        Ok(())
    }

    /// Records `response` as the answer of `seat` to the pending proposal.
    fn give_answer(&mut self, seat: Seat, response: ShortcutResponse) {
        let answers = (self.shortcuts.pending.iter_mut()).flat_map(|p| &mut p.answers);
        for answer in answers.filter(|a| a.seat == seat) {
            answer.given = Some(response);
        }
    }

    /// Withdraws the proposal `seat` made while the other players answer it: the game stands
    /// again at the proposer's priority, the same decision they proposed from.
    ///
    /// # Errors
    ///
    /// [`SessionError::NotDeciding`] where no proposal of `seat`'s waits on answers.
    pub fn cancel_proposal(&mut self, seat: Seat) -> Result<(), SessionError> {
        if (self.shortcuts.pending.as_ref()).is_none_or(|p| p.proposed.proposer != seat) {
            return Err(SessionError::NotDeciding);
        }
        self.withdraw_proposal();
        Ok(())
    }

    /// Withdraws the proposal waiting on answers, if any: the game stands again at its
    /// proposer's priority.
    pub(super) fn withdraw_proposal(&mut self) {
        if let Some(pending) = self.shortcuts.pending.take() {
            self.at = pending.back;
            journal::info(
                "session",
                "shortcut withdrawn",
                json!({ "session": self.session.0, "proposal": pending.number }),
            );
        }
    }

    /// Goes on with the pending proposal, if any, after the human seat `seat` was handed to
    /// the agent: a proposal of theirs goes on from the agent's decision, and one they are
    /// asked, or will be, is answered as the agent answers it ([`Game::ask_next`]).
    pub(super) fn handed_during_proposal(&mut self, seat: Seat) {
        let Some(pending) = &mut self.shortcuts.pending else {
            return;
        };
        if let At::Human(_, Open::Decision(d)) = &pending.back
            && d.decider == seat
        {
            pending.back = At::Agent(d.clone());
        }
        if matches!(self.at, At::Human(_, Open::Proposal(asked)) if asked == seat) {
            self.ask_next();
        }
    }

    /// Answers for `seat`, which a stand-in plays, the proposal it is asked, as an agent
    /// answers ([`run::respond`]).
    pub(super) fn stand_in_responds(&mut self, seat: Seat) {
        let agent = (self.shortcuts.pending.iter())
            .flat_map(|p| &p.answers)
            .find(|a| a.seat == seat)
            .map(|a| a.agent);
        if let Some(response) = agent {
            // The game asks `seat`, so the answer is taken.
            let _ = self.respond_shortcut(seat, response);
        }
    }

    /// The status `viewer` sees of the proposal waiting on answers: asked to answer it, or
    /// waiting on the others as its proposer. None for anyone else, and with no proposal.
    pub(super) fn proposal_status(&self, viewer: Seat) -> Option<Status> {
        let At::Human(_, Open::Proposal(asked)) = self.at else {
            return None;
        };
        let pending = self.shortcuts.pending.as_ref()?;
        let proposed = &pending.proposed;
        if viewer != asked && viewer != proposed.proposer {
            return None;
        }
        let shortcut = self.shortcuts.kept(proposed.index);
        let picks = (shortcut.options.iter().enumerate())
            .filter_map(|(i, option)| {
                let pick = proposed.picks.get(i).copied().unwrap_or(0);
                let alternative = option.alternatives.get(usize::from(pick))?;
                Some(alternative.label.to_owned())
            })
            .collect();
        let proposal = ProposalView {
            proposal: pending.number,
            proposer: on_board!(&self.board, b => {
                crate::protocol::side_in(&b.state, viewer, proposed.proposer)
            }),
            card: shortcut.card.to_owned(),
            summary: shortcut.summary.to_owned(),
            count: proposed.count,
            picks,
        };
        Some(if viewer == asked {
            Status::Proposed { proposal }
        } else {
            Status::AwaitingResponses { proposal }
        })
    }

    /// The view after an agent proposes a shortcut to the humans at its priority, before it
    /// decides, if it does: the proposal waiting on them, or the run it started played on.
    pub(super) fn agent_proposal_view(&mut self) -> Option<crate::protocol::PlayerView> {
        if !matches!(self.at, At::Agent(_)) || self.is_stopped() || !self.agent_proposes() {
            return None;
        }
        if matches!(self.at, At::Playing) {
            self.play_on(false);
        }
        Some(self.view())
    }

    /// Proposes, at the agent's priority where the game stands, the shortcut
    /// [`run::propose`] finds for it, in a game with a human seat ([CR 733.2a]: "the player
    /// with priority may suggest a shortcut by describing a sequence of game choices, for all
    /// players"). An agent proposes at most once a turn, so a loop it ran is not proposed
    /// again at its next priority. Returns whether it proposed one: the game then waits on a
    /// human's answer, or the run has started.
    ///
    /// [CR 733.2a]: https://yawgatog.com/resources/magic-rules/#R7332a
    pub(super) fn agent_proposes(&mut self) -> bool {
        let At::Agent(d) = &self.at else {
            return false;
        };
        if self.humans.is_empty()
            || self.shortcuts().is_empty()
            || self.shortcuts.running()
            || self.shortcuts.pending.is_some()
            || d.kind != DecisionKind::Priority
        {
            return false;
        }
        let d = d.clone();
        let me = d.decider;
        let turn = self.board.turn().number();
        if self.shortcuts.agent_proposed[me.index()] == Some(turn) {
            return false;
        }
        let proposal = if let Some(stub) = &mut self.shortcuts.stub {
            stub(me)
        } else {
            let kept = self.shortcuts.kept_all();
            on_board!(&mut self.board, b => run::propose(
                &self.table,
                &b.state,
                &d.relayout(),
                me,
                kept,
                &mut b.scratch,
            ))
        };
        let Some(proposal) = proposal else {
            return false;
        };
        let Some(&shortcut) = self.shortcuts().get(proposal.shortcut) else {
            return false;
        };
        if !self.shortcut_begins(proposal.shortcut, &d) {
            return false;
        }
        let count = match shortcut.outcome {
            ShortcutOutcome::Win => None,
            ShortcutOutcome::Times { max, .. } => {
                Some(proposal.count.unwrap_or(1).clamp(1, max.max(1)))
            }
        };
        let plan = Plan {
            picks: &proposal.picks,
            opponent: proposal.opponent,
        };
        let Some(trial) = (self.try_plan(proposal.shortcut, &d, plan, trial_count(shortcut)))
            .filter(|trial| trial.reached)
        else {
            return false;
        };
        self.shortcuts.agent_proposed[me.index()] = Some(turn);
        journal::info(
            "session",
            "agent proposed a shortcut",
            json!({ "session": self.session.0, "seat": me.get(), "card": shortcut.card }),
        );
        self.put_proposal(
            Proposed {
                index: proposal.shortcut,
                proposer: me,
                picks: proposal.picks,
                opponent: proposal.opponent,
                count,
                responses: Vec::new(),
            },
            trial,
        );
        true
    }
}

/// The proposer's priority that `back` stands at.
fn proposer_decision(back: &At) -> Decision<Large> {
    match back {
        At::Human(_, Open::Decision(d)) | At::Agent(d) => d.clone(),
        _ => unreachable!("a shortcut is proposed at a priority"),
    }
}
