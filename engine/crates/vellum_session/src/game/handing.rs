//! A human seat handed to the champion agent and taken back ([`Game::hand_to_agent`],
//! [`Game::take_back`]): the agent answers that seat's decisions in between, as it answers an
//! AI seat's, and the seat stays a human's, whose views go on and who may concede.

use vellum_engine::Seat;
use vellum_engine::rng::SplitMix64;
use vellum_search::AgentDecision;

use crate::SessionError;
use crate::ai;
use crate::protocol::PlayerView;
use crate::replay::Entry;

use super::{At, Game, Open, SeatAgent};

impl Game {
    /// Puts the champion agent ([`vellum_search::CHAMPION`]) at the default effort on the human
    /// seat `seat` from its next decision: its open decision, if the game stands at one, or
    /// the next it is asked. A halt of the seat's is gone on from, as the agent is never
    /// halted. Its pass on and every undo point are dropped: what the agent
    /// answers is not the human's to take back. The replay records an [`Entry::HandToAgent`].
    ///
    /// Returns the local human's view where the game changed, none where the agent already
    /// plays the seat.
    ///
    /// # Errors
    ///
    /// When no human plays `seat`, or the game stands at no decision: a replay can only find a
    /// hand-over again at a decision.
    pub fn hand_to_agent(&mut self, seat: Seat) -> Result<Option<PlayerView>, SessionError> {
        Ok(self.hand(seat)?.then(|| self.redraw()))
    }

    /// [`Game::hand_to_agent`] without a view, as a replay makes it: whether the game changed.
    pub(super) fn hand(&mut self, seat: Seat) -> Result<bool, SessionError> {
        self.check_handing(seat)?;
        if self.handed.contains(seat) {
            return Ok(false);
        }
        if !self.agents.iter().any(|a| a.seat == seat) {
            self.add_champion(seat)?;
        }
        self.handed.insert(seat);
        self.passing[seat.index()] = None;
        self.replay
            .log
            .push(Entry::HandToAgent { seat: seat.get() });
        self.at = match self.at.clone() {
            At::Human(_, Open::Decision(d)) if d.decider == seat => At::Agent(d),
            // The session halts only a human; going on from it plays on as an answer to it
            // does, unrecorded, since a replay goes on from it at the same entry.
            At::Human(_, open @ Open::Halt) if self.open_seat(&open) == seat => {
                self.answered = Some(self.board.stack());
                At::Playing
            }
            at => at,
        };
        self.after_handing();
        // A proposal the seat was asked to answer is answered as the agent answers one.
        if matches!(self.at, At::Human(_, Open::Proposal(asked)) if asked == seat) {
            self.agent_responds(seat);
        }
        Ok(true)
    }

    /// Gives the human seat `seat` back to its human from its next decision: the agent's
    /// open decision of the seat's, if the game stands at one, opens to the human as it is,
    /// without the session's automatic answers. The replay records an [`Entry::TakeBack`].
    ///
    /// Returns the local human's view where the game changed, none where the human already
    /// plays the seat.
    ///
    /// # Errors
    ///
    /// As [`Game::hand_to_agent`].
    pub fn take_back(&mut self, seat: Seat) -> Result<Option<PlayerView>, SessionError> {
        Ok(self.give_back(seat)?.then(|| self.redraw()))
    }

    /// [`Game::take_back`] without a view, as a replay makes it: whether the game changed.
    pub(super) fn give_back(&mut self, seat: Seat) -> Result<bool, SessionError> {
        self.check_handing(seat)?;
        if !self.handed.contains(seat) {
            return Ok(false);
        }
        self.handed.remove(seat);
        self.replay.log.push(Entry::TakeBack { seat: seat.get() });
        if let At::Agent(d) = self.at.clone()
            && d.decider == seat
        {
            self.seq += 1;
            self.at = At::Human(self.decision_id(), Open::Decision(d));
        }
        self.after_handing();
        Ok(true)
    }

    /// Whether the game stands at a decision, a human's or an agent's, where a hand-over or
    /// a take-back can be made ([`Game::hand_to_agent`]).
    pub fn at_decision(&self) -> bool {
        matches!(self.at, At::Agent(_) | At::Human(..))
    }

    /// Whether the agent answers the human seat `seat`'s decisions ([`Game::hand_to_agent`]).
    pub fn handed(&self, seat: Seat) -> bool {
        self.handed.contains(seat)
    }

    /// How many seats the game began with: each human's and each AI seat's.
    pub(super) fn seat_count(&self) -> usize {
        let ai_seats = (self.agents.iter())
            .filter(|a| !self.humans.contains(&a.seat))
            .count();
        ai_seats + self.humans.len().max(1)
    }

    fn check_handing(&self, seat: Seat) -> Result<(), SessionError> {
        if !self.humans.contains(&seat) {
            return Err(SessionError::NotHuman { seat: seat.get() });
        }
        if !self.at_decision() {
            return Err(SessionError::NotDeciding);
        }
        Ok(())
    }

    /// Adds the champion to play `seat`, in seat order among the agents. It draws from a
    /// stream of its own, from the game's seed and the seat, so a game resumed from its save
    /// asks the same agent.
    fn add_champion(&mut self, seat: Seat) -> Result<(), SessionError> {
        let seed =
            SplitMix64::new(self.replay.seed ^ 0x3c6e_f372 ^ u64::from(seat.get())).next_u64();
        let agent = ai::seat_agent(
            vellum_search::CHAMPION,
            &self.table,
            seed,
            self.budget,
            self.seat_count(),
        )?;
        let at = (self.agents.iter())
            .position(|a| a.seat > seat)
            .unwrap_or(self.agents.len());
        self.agents.insert(
            at,
            SeatAgent {
                seat,
                agent,
                next: AgentDecision(0),
            },
        );
        Ok(())
    }

    /// What every hand-over and take-back does after it: no answer before it can be taken
    /// back, since the undo points name the seats that answered, and no prompt of the open
    /// decision's is held any more.
    fn after_handing(&mut self) {
        self.undo.clear();
        self.before_cast = None;
        self.run = None;
        self.prompt = None;
    }
}
