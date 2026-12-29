//! Run the selected mode once, between the deal and the first decision.

use vellum_card::{FaceIx, Types};
use vellum_engine::edit::EditError;
use vellum_engine::reference::Library;
use vellum_engine::{Choice, GameTable, Layout, Seat, put_onto_battlefield};
use vellum_module::{Msg, Prepare, Setup, SetupInput, Zone};

use super::boards::Board;
use super::edits::checked_change;
use super::{Boards, Game};
use crate::SessionError;
use crate::replay::SetupStep;

struct Position<'a> {
    game: &'a mut Game,
    answer: &'a mut dyn FnMut(Seat, &Msg, &[Msg]) -> Choice,
}

fn valid_count(count: usize) -> bool {
    (1..=usize::from(u16::MAX)).contains(&count)
}

fn invalid(reason: &str) -> Msg {
    Msg::error_cause(reason.to_owned())
}

impl Position<'_> {
    fn record(&mut self, step: SetupStep) -> Result<(), Msg> {
        self.game.setup_step(&step)?;
        self.game.replay.setup.push(step);
        Ok(())
    }
}

impl Setup for Position<'_> {
    fn place(&mut self, owner: Seat, card: &str, zone: Zone) -> Result<(), Msg> {
        self.record(SetupStep::Place {
            player: owner.get(),
            card: card.to_owned(),
            zone: zone.into(),
        })
    }

    fn enter(&mut self, owner: Seat, card: &str) -> Result<(), Msg> {
        self.record(SetupStep::Enter {
            player: owner.get(),
            card: card.to_owned(),
        })
    }

    fn shuffle_library(&mut self, owner: Seat) -> Result<(), Msg> {
        self.record(SetupStep::Shuffle {
            player: owner.get(),
        })
    }

    fn choose(&mut self, seat: Seat, prompt: Msg, candidates: &[Msg]) -> Result<Choice, Msg> {
        if seat.index() >= self.game.seat_count() || !valid_count(candidates.len()) {
            return Err(invalid("invalid setup seat or candidate count"));
        }
        let choice = (self.answer)(seat, &prompt, candidates);
        let Choice::Index(index) = choice else {
            return Err(invalid("expected a setup candidate"));
        };
        self.record(SetupStep::Answer {
            player: seat.get(),
            index,
            candidates: candidates.len(),
        })?;
        Ok(choice)
    }
}

impl Game {
    pub(crate) fn prepare_position(
        &mut self,
        input: SetupInput<'_>,
        prepare: Prepare,
        answer: &mut dyn FnMut(Seat, &Msg, &[Msg]) -> Choice,
    ) -> Result<(), SessionError> {
        prepare(input, &mut Position { game: self, answer })
            .map_err(|reason| SessionError::Deck { reason })
    }

    pub(super) fn setup_step(&mut self, step: &SetupStep) -> Result<(), Msg> {
        let player = match *step {
            SetupStep::Place { player, .. }
            | SetupStep::Enter { player, .. }
            | SetupStep::Shuffle { player }
            | SetupStep::Answer { player, .. } => player,
        };
        let seat = Seat::try_new(player)
            .filter(|s| s.index() < self.seat_count())
            .ok_or_else(|| invalid("invalid setup seat"))?;
        if let SetupStep::Answer {
            index, candidates, ..
        } = *step
        {
            return if usize::from(index) < candidates && valid_count(candidates) {
                Ok(())
            } else {
                Err(invalid("invalid setup candidate"))
            };
        }
        let error = |e: EditError| Msg::error_cause(e.to_string());
        if let Boards::Small(b) = &mut self.board {
            match apply(b, &self.table, seat, step) {
                Err(EditError::Full) => {
                    let (state, events) = (b.state, b.scratch.events.len());
                    self.board.widen(&state, events);
                }
                result => return result.map_err(error),
            }
        }
        let Boards::Large(b) = &mut self.board else {
            unreachable!("widened to Large")
        };
        apply(b, &self.table, seat, step).map_err(error)
    }
}

fn apply<L: Layout>(
    b: &mut Board<L>,
    table: &GameTable,
    seat: Seat,
    step: &SetupStep,
) -> Result<(), EditError> {
    checked_change(b, table, matches!(step, SetupStep::Enter { .. }), |b| {
        let s = &mut b.state;
        let (name, zone) = match step {
            SetupStep::Shuffle { .. } => return Ok(s.shuffle_library(seat)?),
            SetupStep::Place { card, zone, .. } => (card, Some(Zone::from(*zone))),
            SetupStep::Enter { card, .. } => (card, None),
            SetupStep::Answer { .. } => unreachable!("checked before applying"),
        };
        let slot = s
            .library_cards_from_top(seat)
            .find(|&slot| s.definition_name(table, slot) == name)
            .ok_or(EditError::NoSuchCard)?;
        let card = s
            .card_in(s.object_ref(slot), Library)
            .ok_or(EditError::NoSuchObject)?;
        if zone.unwrap_or(Zone::Battlefield) == Zone::Battlefield
            && !s.copiable(slot).types(table).intersects(Types::PERMANENT)
        {
            return Err(EditError::NoSuchCard);
        }
        if let Some(zone) = zone {
            if !matches!(
                zone,
                Zone::Battlefield | Zone::Hand | Zone::Library | Zone::Exile | Zone::Graveyard
            ) {
                return Err(EditError::NoSuchObject);
            }
            if s.in_shared_zone(slot) && !matches!(zone, Zone::Library | Zone::Graveyard) {
                s.claim(slot, seat);
            }
            s.board().place(card.slot(), zone)?;
        } else {
            let mut game = vellum_engine::Game::new(s, table, &mut b.scratch.events);
            put_onto_battlefield(&mut game, card.into(), seat, FaceIx::FRONT, None)?;
        }
        Ok(())
    })
}
