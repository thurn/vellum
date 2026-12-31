//! The steps that a player may skip as they would begin ([`vellum_card::Replaced::BeginStep`]): "If you
//! would begin your draw step, you may skip that step instead. If you do, you gain 2 life."
//!
//! Implements: none. Asks about a step before the turn structure begins it (see CR 614.10).
//!
//! The question comes once the step before has ended, and a step that is skipped never begins, so
//! nothing triggers at its beginning. Only a run that can stop asks it: [`may_ask`] has the step end on
//! a copy of the state ([`crate::turn::paused_step`]).

use vellum_card::{Prompt, Purpose, Replaced, Replacement, Rewrite};

use super::{ReplacementKind, may_replace, statics};
use crate::bitboard::Bitboard;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::{Game, life};
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement::event::Sink;
use crate::state::{ObjectRef, State, TurnStep};
use crate::table::GameTable;
use vellum_kernel::Number as _;

/// What follows a step that a player skipped, done as the next one begins (see [CR 614.10b]): "That
/// action is considered to be the first thing that happens during the next step, phase, or turn to
/// actually occur."
///
/// [CR 614.10b]: https://yawgatog.com/resources/magic-rules/#R61410b
#[derive(Clone, Copy, Debug)]
pub(crate) struct Skipped<L: Layout> {
    source: ObjectRef<L>,
    player: Seat,
    life: u8,
}

/// Whether the end of the step in progress may ask whether the next one is skipped, so that it must
/// run where it can stop. One test of the table in a game with no such card.
#[inline]
pub(crate) fn may_ask<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    // What follows a cleanup step is another one, or a turn that begins on its own way
    // ([`super::turn_start_may_ask`]).
    t.replaces_any().replaces(ReplacementKind::BeginStep)
        && s.turn().step() != TurnStep::Cleanup
        && any_offer(s, t)
}

#[cold]
#[inline(never)]
fn any_offer<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    let active = s.turn().active();
    s.battlefield().iter().any(|&slot| {
        s.controller(slot) == active && may_replace(s, t, slot, ReplacementKind::BeginStep)
    })
}

/// Whether the active player skips `step`, which is about to begin, and what follows if so. Each
/// permanent that lets them skip it is asked about in turn, until they skip it: a step can be skipped
/// once. See [CR 614.10]: "Once a step, phase, or turn has started, it can no longer be skipped".
///
/// [CR 614.10]: https://yawgatog.com/resources/magic-rules/#R61410
#[cold]
#[inline(never)]
pub(crate) fn ask<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    step: TurnStep,
) -> Result<Option<Skipped<L>>, Full> {
    crate::continuous::layers::refresh(s, t, sink)?;
    let player = s.turn().active();
    for index in 0..s.battlefield().len() {
        let slot = s.battlefield()[index];
        if s.controller(slot) != player || !may_replace(s, t, slot, ReplacementKind::BeginStep) {
            continue;
        }
        let Some((_, ability, life)) = statics(s, t, slot, |_, replacement| {
            if let Replacement {
                replaces: Replaced::BeginStep(of),
                rewrite: Rewrite::MaySkipStepForLife(life),
            } = *replacement
                && of == step
            {
                Some(life)
            } else {
                None
            }
        })
        .next() else {
            continue;
        };
        let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
        // First the answer of a run that cannot stop: the step begins.
        options.push(Opt::No)?;
        options.push(Opt::Yes)?;
        let prompt = Prompt::new(Purpose::SkipStep).count(life.into());
        let question = Decision::options(player, DecisionKind::YesNo, options, prompt)
            .about(Bitboard::single(slot));
        let answer = super::answer(s, sink, &question)?;
        if question.candidates.option(answer) == Some(Opt::Yes) {
            crate::coverage::hit(ability);
            return Ok(Some(Skipped {
                source: s.object_ref(slot),
                player,
                life,
            }));
        }
    }
    Ok(None)
}

impl<L: Layout> Skipped<L> {
    /// Does what follows the skipped step, as the next one begins.
    #[cold]
    #[inline(never)]
    pub(crate) fn follow(
        self,
        s: &mut State<L>,
        t: &GameTable,
        sink: &mut Sink<L>,
    ) -> Result<(), Full> {
        let amount = L::Life::try_from_u64(self.life.into()).ok_or(Full::here())?;
        sink.enter_source(|| self.source);
        let gained = life::gain_by(&mut Game::new(s, t, sink), self.player, self.player, amount);
        sink.leave();
        gained
    }
}
