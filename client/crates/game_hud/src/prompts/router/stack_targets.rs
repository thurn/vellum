//! The abilities on the stack that the open prompt offers as targets or asks about.
//!
//! The session names an ability on the stack by its place there, and the table names it by the
//! number the view's script gave it, which the session does not know. So a choice of targets
//! that offers an ability arrives as `ShapeBody::Candidates`, with no marks. The table knows
//! both names, so the marks are added here, and a press on a marked card chooses its candidate.
//!
//! For the same reason, a question about one ability (`PromptView::about_ability`) has its mark
//! added here.

use game_play::play::Show;
use vellum_protocol::PlayerView;
use vellum_protocol::prompt::{Marked, ShapeBody};
use vellum_protocol::protocol::{Candidate, CandidateIndex, DecisionView, StackItem, Status};
use vellum_protocol::script::{Mark, Subject};

use super::{Router, StackScroll};
use crate::prompts::candidates::on_stack;

/// The first candidate of `decision`, unless it is pressed on the stack.
pub(super) fn default_candidate(
    decision: &DecisionView,
    view: &PlayerView,
) -> Option<CandidateIndex> {
    let first = decision.candidates.first()?;
    (!on_stack(&decision.prompt, first, view)).then_some(CandidateIndex(0))
}

/// What the table calls the ability at `place` on the stack of `view`, counted from the bottom,
/// where `numbers` are those of the stack's abilities, bottom first.
fn ability_at(view: &PlayerView, place: u16, numbers: &[u32]) -> Option<Subject> {
    let is_ability = |item: &&StackItem| matches!(item, StackItem::Ability { .. });
    let place = usize::from(place);
    view.stack.get(place).filter(is_ability)?;
    let below = view.stack[..place].iter().filter(is_ability).count();
    numbers.get(below).map(|&id| Subject::Ability { id })
}

/// Where `on` stands on the stack of `view`, counted from the bottom, where `numbers` are those
/// of the stack's abilities, bottom first.
fn place_of(view: &PlayerView, on: Subject, numbers: &[u32]) -> Option<usize> {
    match on {
        Subject::Ability { id } => {
            let nth = numbers.iter().position(|&number| number == id)?;
            (view.stack.iter().enumerate())
                .filter(|(_, item)| matches!(item, StackItem::Ability { .. }))
                .nth(nth)
                .map(|(place, _)| place)
        }
        Subject::Object { slot } => (view.stack.iter())
            .position(|item| matches!(item, StackItem::Spell { slot: s, .. } if *s == slot)),
        Subject::Player { .. } => None,
    }
}

impl Router {
    /// Marks each target on the stack that the open decision offers and the session has not
    /// marked, and the ability the prompt asks about. The show must have settled on the
    /// decision's view, because the script that leads to that view numbers its abilities.
    pub(super) fn mark_stack_targets(&mut self, show: &Show) {
        let Some((id, prompt)) = &mut self.prompt else {
            return;
        };
        if prompt.body != ShapeBody::Candidates && prompt.about_ability.is_none() {
            return;
        }
        let Some(view) = show.latest().map(|update| &update.view) else {
            return;
        };
        let Status::Deciding { decision } = &view.status else {
            return;
        };
        if decision.id != *id {
            return;
        }
        let numbers = show.table().abilities();
        if let Some(on) = (prompt.about_ability).and_then(|at| ability_at(view, at, numbers))
            && !prompt.marks.iter().any(|marked| marked.on == on)
        {
            let mark = Mark::Selected;
            prompt.marks.push(Marked { on, mark });
        }
        if prompt.body != ShapeBody::Candidates {
            return;
        }
        self.unheld.on_stack.clear();
        for (index, candidate) in (0..).zip(&decision.candidates) {
            if !on_stack(prompt, candidate, view) {
                continue;
            }
            let on = match candidate.option {
                Candidate::Ability { place } => ability_at(view, place, numbers),
                Candidate::Object { slot } => Some(Subject::Object { slot }),
                _ => None,
            };
            let Some(on) = on else {
                continue;
            };
            self.unheld.on_stack.push((on, CandidateIndex(index)));
            if !prompt.marks.iter().any(|marked| marked.on == on) {
                prompt.marks.push(Marked {
                    on,
                    mark: Mark::Eligible,
                });
            }
        }
    }

    /// Brings a target on the stack into view when the open prompt offers some and none is
    /// drawn, and, once a prompt offers none, returns a stack it scrolled to its top, so that
    /// what is put on the stack next is seen. Returns whether the stack scrolled. The show must
    /// have settled on an open prompt's view.
    pub(super) fn reveal_stack_targets(&mut self, show: &mut Show) -> bool {
        let in_view = show.stack_in_view();
        // The highest marked item, and whether any marked item is drawn. This runs in a drawn
        // frame, so it collects nothing.
        let wanted = self.marked_on_stack(show).fold(None, |found, place| {
            let (highest, seen) = found.unwrap_or((place, false));
            Some((highest.max(place), seen || in_view.contains(&place)))
        });
        match wanted {
            Some((_, true)) => false,
            Some((highest, false)) => {
                let scrolled = show.reveal_on_stack(highest);
                if scrolled {
                    self.stack_scroll = StackScroll::AtTargets;
                }
                scrolled
            }
            None => {
                std::mem::take(&mut self.stack_scroll) == StackScroll::AtTargets
                    && show.show_stack_top()
            }
        }
    }

    /// Where on the stack, counted from the bottom, the items are that the open prompt marks as
    /// ones it may choose or asks about.
    fn marked_on_stack<'a>(&'a self, show: &'a Show) -> impl Iterator<Item = usize> + 'a {
        let numbers = show.table().abilities();
        (self.prompt.as_ref().zip(show.latest()).into_iter()).flat_map(
            move |((_, prompt), view)| {
                (prompt.marks.iter())
                    .filter(|marked| {
                        marked.mark == Mark::Eligible
                            || (prompt.about_ability.is_some() && marked.mark == Mark::Selected)
                    })
                    .filter_map(move |marked| place_of(&view.view, marked.on, numbers))
            },
        )
    }

    /// The candidate that a press on `on` chooses, where the session holds no state for the
    /// open prompt.
    #[must_use]
    pub fn stack_target(&self, on: Subject) -> Option<CandidateIndex> {
        (self.unheld.on_stack.iter())
            .find(|(target, _)| *target == on)
            .map(|&(_, index)| index)
    }
}
