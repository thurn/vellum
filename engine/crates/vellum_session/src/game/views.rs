//! Drawing the views of the game that the human and the agent's seat are shown.

use vellum_engine::event::{Event, Recipient, Tagged};
use vellum_engine::{
    Large, Layout, Observation, Outcome, PlayerSet, Relayout, Scratch, Seat, SlotId as _, Zone,
    observe, observe_with_resolving, paused_events,
};

use vellum_engine::state::ObjectRef;

use crate::preview;
use crate::protocol::{
    Drawn, LossReason, Moment, ObjectId, PlayerView, Status, ZoneName, heard,
    hold_back_activation_being_paid, keep_exhaust_unused, last_loser, loss_reason,
    player_view_after, side,
};
use crate::script::Subject;

use super::{At, Boards, Game, Open, on_board};

impl crate::MatchState {
    /// Scores the finished game and settles both pools while its table is still available.
    pub fn finish_game(
        &mut self,
        game: &Game,
    ) -> Result<bool, vellum_protocol::match_play::SideboardError> {
        on_board!(&game.board, b => self.finish_board(
            game.session(), game.replay(), &game.table, &b.state,
        ))
    }
}

impl Game {
    /// The human's view now, with the engine's events since the previous view. A view in a
    /// paused resolution shows its body done up to its question (§7.3), so it reports the
    /// events of that, once: the card a loot draws comes into the hand before the discard is
    /// asked, not after. The body executes them again whenever it runs on, after an answer,
    /// and those repeats go unreported.
    /// Builds the human's current [`PlayerView`] without advancing the game.
    pub fn view(&mut self) -> PlayerView {
        let (fresh, paused) = self.unreported_events();
        self.note_hurt(&fresh);
        self.note_exiled(&fresh);
        // The loser's cause, from the event that ended the game.
        if let At::Over {
            outcome: Outcome::Win(winner),
            cause: None,
            ..
        } = self.at
        {
            let loser = on_board!(&mut self.board, b => {
                last_loser(observe(&b.state, &self.table, &mut b.scratch, self.viewer), winner)
            });
            let found = fresh.iter().find_map(|e| match e.event {
                Event::Lose { player, cause } if player == loser => Some(cause),
                _ => None,
            });
            if let At::Over { cause, hurt_by, .. } = &mut self.at {
                *cause = found;
                *hurt_by = self.hurt_by[loser.index()];
            }
        }
        self.shortcuts.show_told();
        self.said = self.names.follow(&self.table, &fresh);
        self.events = fresh;
        self.revealed = std::mem::take(&mut self.pending_revealed);
        self.throws.tell();
        self.paused = paused;
        self.draw()
    }

    /// Records what last lowered the life of `player`, which where a team shares its life
    /// ([CR 810.9](https://yawgatog.com/resources/magic-rules/#R8109)) is its teammates' too.
    fn note_source(&mut self, player: Seat, source: Option<ObjectRef<Large>>) {
        let lowered = on_board!(&self.board, b => if b.state.shares_totals() {
            b.state.team(player)
        } else {
            PlayerSet::only(player)
        });
        for player in lowered.in_seat_order() {
            self.hurt_by[player.index()] = source;
        }
    }

    /// Keeps, for each player, what dealt the damage that last lowered their life in `events`,
    /// which names the culprit should they lose by it.
    fn note_hurt(&mut self, events: &[Tagged<Large>]) {
        for e in events {
            match e.event {
                Event::Damage {
                    source,
                    to: Recipient::Player(player),
                    ..
                } => self.note_source(player, Some(source)),
                Event::LifeLoss { player, .. } => self.note_source(player, None),
                Event::LeftGame { player, cause } => {
                    self.departed[player.index()] = Some(loss_reason(&cause));
                }
                _ => {}
            }
        }
    }

    /// Keeps which cards entered exile during the current turn, for the inspector.
    fn note_exiled(&mut self, events: &[Tagged<Large>]) {
        let current_turn = on_board!(&self.board, b => b.state.turn().number());
        if self.exiled_this_turn.0 == 0 {
            self.exiled_this_turn.0 = current_turn;
        }
        for e in events {
            match e.event {
                Event::StepBegins { turn, .. } if turn != self.exiled_this_turn.0 => {
                    self.exiled_this_turn.0 = turn;
                    self.exiled_this_turn.1.clear();
                }
                Event::ZoneChange {
                    object, from, to, ..
                } => {
                    let id = ObjectId(object.slot.num());
                    if to == Zone::Exile {
                        if !self.exiled_this_turn.1.contains(&id) {
                            self.exiled_this_turn.1.push(id);
                        }
                    } else if from == Zone::Exile {
                        self.exiled_this_turn.1.retain(|&s| s != id);
                    }
                }
                _ => {}
            }
        }
        if self.exiled_this_turn.0 != current_turn {
            self.exiled_this_turn.0 = current_turn;
            self.exiled_this_turn.1.clear();
        }
    }

    /// Drops the engine's events since the last view, as a replay does where live play drew a
    /// view, still noting what hurt each player ([`Game::note_hurt`]): a game replayed to its
    /// end names the culprit of its loss as live play did.
    ///
    /// It keeps the paused resolution's events as [`Game::view`] does, so that the next view
    /// drawn leaves out their repeats as live play did. Otherwise a replay that skipped the
    /// view of a "you may reveal it" question, asked after a look at the top card of a library,
    /// reported that look again in the view after the answer.
    pub(super) fn skip_events(&mut self) {
        let (events, paused) = self.unreported_events();
        self.shortcuts.show_told();
        self.paused = paused;
        self.pending_revealed.clear();
        self.throws.forget();
        self.note_hurt(&events);
        self.note_exiled(&events);
    }

    /// The engine's events since the last view that it has not reported yet, and the events
    /// of the paused resolution's body up to its question, if one is paused. A view in a paused
    /// resolution reports that body's events once (§7.3); the body executes them again
    /// whenever it runs on after an answer, and those repeats are left out.
    fn unreported_events(&mut self) -> (Vec<Tagged<Large>>, Vec<Tagged<Large>>) {
        let mut fresh = self.fresh_events();
        let seen = self.paused.len();
        if seen > 0
            && let Some(at) = fresh.windows(seen).position(|w| w == self.paused)
        {
            fresh.drain(at..at + seen);
        }
        let paused: Vec<Tagged<Large>> = on_board!(&mut self.board, b => {
            paused_events(&b.state, &self.table, &mut b.scratch)
                .iter()
                .map(Relayout::relayout)
                .collect()
        });
        fresh.extend_from_slice(
            paused
                .strip_prefix(self.paused.as_slice())
                .unwrap_or(&paused),
        );
        (fresh, paused)
    }

    /// Starts a new screen and forgets stack names and damage from the old game at a restart.
    fn fresh_events(&mut self) -> Vec<Tagged<Large>> {
        // A shortcut's run held back the events of its first iteration, and of the rest those
        // that end a game.
        let mut events = std::mem::take(&mut self.shortcuts.held);
        events.extend(self.board.drain_events());
        if let Some(restart) = events
            .iter()
            .rposition(|e| matches!(e.event, Event::GameRestarted))
        {
            events.drain(..=restart);
            self.names.forget_stack();
            self.paused.clear();
            self.pending_revealed.clear();
            self.revealed.clear();
            self.throws.forget();
            self.hurt_by = Default::default();
            self.departed = Default::default();
            self.exiled_this_turn = (0, Vec::new());
            self.before_cast = None;
            self.passing = [None; Seat::MAX];
            self.run = None;
            for screen in &mut self.screens {
                screen.forget();
            }
        }
        events
    }

    /// The human's view now, with the events of the latest view.
    pub(super) fn draw(&mut self) -> PlayerView {
        let view = self.draw_for(self.viewer);
        self.passes_on = self.pass_on_target();
        view
    }

    /// Compares every view the game draws from now on with one drawn in full, which panics if
    /// they differ. A debug build does so in a sample of games; a test that plays games to hold
    /// partly drawn views to full ones does so in all of its own.
    pub fn check_drawings(&mut self) {
        on_board!(&mut self.board, b => b.drawings.checked = true);
    }

    /// Plays on without the engine's checks of itself, which a debug build makes at each step
    /// ([`Scratch::leave_unchecked`]).
    pub(crate) fn leave_engine_unchecked(&mut self) {
        on_board!(&mut self.board, b => b.scratch.leave_unchecked());
    }

    pub(super) fn draw_for(&mut self, viewer: Seat) -> PlayerView {
        let reviewing = self.reviewing();
        let cancellable = self.cancellable();
        let halted = self.halted_seat();
        let stops = self.stops_of(viewer);
        let practice = self.practice_throws(viewer);
        let (mut view, heard) = on_board!(&mut self.board, b => {
            // The session's decision, stack entry and events, in the game's layout.
            let decision = match &self.at {
                At::Agent(d) | At::Human(_, Open::Decision(d)) => Some(d.relayout()),
                _ => None,
            };
            // The preview can peel a spell copy before asking. The remaining batch keeps its
            // slot, so use the peeled copy's entry and position from the same replay.
            let (obs, resolving) =
                observe_with_resolving(&b.state, &self.table, &mut b.scratch, viewer);
            let place = resolving.as_ref().map(|(place, _)| *place);
            let resolving = resolving.map(|(_, entry)| entry);
            let events: Vec<Event<_>> = self.events.iter().map(|e| e.event.relayout()).collect();
            let asked = decision.as_ref().filter(|d| d.decider == viewer);
            let moment = match (&self.at, asked) {
                (At::Playing, _) => Moment::Playing,
                (At::Human(id, Open::Decision(_)), Some(d)) => {
                    Moment::Deciding(*id, d, resolving.as_ref())
                }
                (At::Human(id, Open::Halt), _) if halted == Some(viewer) => Moment::Halted(*id),
                (At::Human(..), _) => Moment::WaitingForHuman {
                    resolving: resolving.as_ref(),
                    decision: decision.as_ref(),
                },
                (At::Agent(_), _) => Moment::Thinking {
                    resolving: resolving.as_ref(),
                    decision: decision.as_ref(),
                },
                (
                    At::Over {
                        outcome,
                        cause,
                        hurt_by,
                    },
                    _,
                ) => Moment::Over {
                    outcome: *outcome,
                    cause: cause.as_ref().map(Relayout::relayout),
                    hurt_by: hurt_by.as_ref().map(Relayout::relayout),
                },
                (At::Stopped, _) => Moment::Stopped,
            };
            // Rooted at the committed state, whose paused resolution says which cards hidden
            // picks have picked (`ObjectView::hidden_pick`).
            let shown = obs.shown();
            let mut view = b.drawings.view(viewer, |before| {
                let (t, said) = (&self.table, &self.said);
                let mut view = player_view_after(t, obs, moment, stops, &events, said, before);
                self.printings.show(&mut view);
                view
            });
            if !self.replay.carried_chooser {
                view.turn.flip_winner = self.flip_winner.map(|p| side(obs, p));
            }
            mark_left(&mut view, obs, self.departed);
            mark_entered_exile(&mut view, &self.exiled_this_turn);
            // The stack as the engine's events name it: what the position shows, and the
            // resolving entry where it was.
            let below = place.unwrap_or(shown.stack().len()).min(shown.stack().len());
            let (under, over) = shown.stack().split_at(below);
            self.names.agree(under.iter().chain(&resolving).chain(over));
            let mut names: Vec<Subject> = self.names.stack().to_vec();
            let placed = place.is_some() && keep_below_casts(&mut view, shown.stack().len(), over.len());
            if place.is_some() && !placed {
                let asking = names.remove(below);
                names.push(asking);
            }
            let held = view.stack.len();
            let exhausting = hold_back_activation_being_paid(&mut view, &self.table, shown);
            if view.stack.len() < held {
                // The held back entry was the view's top one: the last named, unless the
                // resolving entry is named above it and listed apart.
                let apart = view.resolving_index().is_some() && over.is_empty();
                names.remove(names.len() - 1 - usize::from(apart));
            }
            let mut heard = heard(&self.table, obs, &events, &self.said, names);
            heard.revealed.extend(self.revealed.iter().cloned());
            heard.throws.clone_from(&self.throws.told);
            if let Some(d) = asked {
                preview::add_previews(&mut view, &b.state, &self.table, &mut Scratch::for_trial(), d);
            }
            if let Status::Deciding { decision } = &mut view.status {
                decision.cancellable = cancellable;
                if reviewing {
                    decision.pass_on = None;
                }
            }
            super::prompts::hold(
                &mut self.prompt,
                &mut view,
                &b.state,
                shown,
                &self.table,
                asked,
                practice,
            );
            b.drawings.keep(viewer, Drawn::new(shown, &view.objects));
            keep_exhaust_unused(&mut view, exhausting);
            (view, heard)
        });
        self.show_undo(&mut view);
        self.show_shortcuts(viewer, &mut view);
        view.script = Some(self.screens[viewer.index()].script(&view, &heard));
        view
    }

    /// Writes into the open decision what an undo there takes back, and the shortcuts it offers.
    fn show_undo(&mut self, view: &mut PlayerView) {
        if let Status::Deciding { decision } = &mut view.status {
            let undo = if self.undoable() { self.undo.len() } else { 0 };
            decision.undo = u16::try_from(undo).unwrap_or(u16::MAX);
            decision.undo_depth = u32::try_from(self.undo_depth()).unwrap_or(u32::MAX);
            // Any human seat deciding at its priority is offered the shortcuts it may propose.
            decision.shortcuts = self.shortcut_offers(decision.id);
        }
    }
}

/// Writes why each player who left the game did, as `departed` has it by seat. A game rebuilt
/// from a turn's board has no record of the events of one who left before that turn.
fn mark_left<L: Layout>(
    view: &mut PlayerView,
    obs: Observation<'_, L>,
    departed: [Option<LossReason>; Seat::MAX],
) {
    let shown = obs.shown();
    let players = shown.players();
    for seat in shown
        .seated()
        .in_seat_order()
        .filter(|&p| !players.contains(p))
    {
        view.players.at_mut(side(obs, seat)).left =
            Some(departed[seat.index()].unwrap_or(LossReason::Effect));
    }
}

/// Marks the cards of `view` that entered exile this turn, as `entered`, the turn it is about
/// and their slots, says (`Game::exiled_this_turn`), where the viewer knows them.
fn mark_entered_exile(view: &mut PlayerView, entered: &(u16, Vec<ObjectId>)) {
    let (turn, slots) = entered;
    if *turn != view.turn.number || slots.is_empty() {
        return;
    }
    for object in &mut view.objects {
        if object.zone == ZoneName::Exile && object.name.is_some() && slots.contains(&object.slot) {
            object.entered_exile_this_turn = true;
        }
    }
}

/// Puts the entry `view` shows resolving beneath the `above` entries cast since it began to,
/// which are on top of it
/// ([CR 608.2g](https://yawgatog.com/resources/magic-rules/#R6082g)). Returns whether the view
/// shows it: in the stack list, or apart as the viewer's decision has it.
fn keep_below_casts(view: &mut PlayerView, entries: usize, above: usize) -> bool {
    if let Status::Deciding { decision } = &mut view.status {
        if decision.resolving.is_none() {
            return false;
        }
        decision.resolving_above = u32::try_from(above).unwrap_or(u32::MAX);
        return true;
    }
    // A view of another seat's question lists it at the end of the stack.
    let listed = view.stack.len() > entries;
    if listed {
        let from = view.stack.len() - 1 - above;
        view.stack[from..].rotate_right(1);
    }
    listed
}
