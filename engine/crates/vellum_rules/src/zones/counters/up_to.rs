//! "Put up to [most] [kind] counters on [permanents]": the player names how many.
//!
//! See [CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d): "If an effect of a spell
//! or ability offers any choices other than choices already made as part of casting the
//! spell, activating the ability, or otherwise putting the spell or ability on the stack, the
//! player announces these while applying the effect."
//!
//! Implements: none. Puts counters as its parent module does (see CR 122.1).

use vellum_card::{Amount, Objects};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::{Putter, Together, listened};
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Stop};
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::replacement::event::CounterAction;
use crate::state::{CounterKind, SLOTS};

/// [`instruction`] with a limit worked out as it is carried out (see CR 608.2h). A limit above
/// what a choice can list is that many.
#[cold]
#[inline(never)]
pub(crate) fn amount_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    kind: CounterKind,
    most: &'static Amount,
) -> Result<Outcome<L>, Stop> {
    let most = run.scene().amount(*most)?;
    instruction(run, objects, kind, most.to_u8_saturating())
}

/// Asks the controller for a number from none to `most` for each permanent of `objects`, in
/// the order they entered, then puts that many counters of `kind` on each. The counters of one
/// permanent are put at one time, so lore counters cross all the chapters they pass together
/// (see CR 715.2b). With no permanent nothing is asked. The outcome counts the
/// counters put and names every permanent asked about, so that "it" in the instruction after
/// is the same permanent when the player chose none.
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    kind: CounterKind,
    most: u8,
) -> Result<Outcome<L>, Stop> {
    let player = run.you();
    let mut left = run.permanents(objects);
    let mut chosen: L::Queue<_, SLOTS> = Default::default();
    let mut asked = Bitboard::EMPTY;
    while let Some(permanent) = run.state().next_permanent(&mut left) {
        asked.insert(permanent.slot());
        let mut numbers: L::Queue<Opt<L>, OPTIONS> = Default::default();
        for n in 0..=most {
            numbers.push(Opt::Number(L::Count::from(n)))?;
        }
        let question = Decision::options(
            player,
            DecisionKind::Mode,
            numbers,
            Prompt::put_counters(kind, most),
        )
        .about(Bitboard::single(permanent.slot()));
        let (game, resolution) = run.resolving();
        let answer = resolution.answer(game, &question)?;
        if let Some(Opt::Number(n)) = question.candidates.option(answer)
            && !n.is_zero()
        {
            chosen.push(Some((permanent, n)))?;
        }
    }
    let by = Putter::effect(player);
    let mut added = 0_u32;
    let game = run.game();
    let mut together = listened(game.table).then(|| Together::new(by));
    for &(permanent, n) in chosen.iter().flatten() {
        added += u32::from(n.to_u8_saturating());
        match &mut together {
            Some(together) => together.add(game, permanent, kind, n, CounterAction::Plain)?,
            None => super::add(game, permanent, kind, n, by)?,
        }
    }
    if let Some(together) = together {
        together.finish(game.state, game.table)?;
    }
    Ok(Outcome::of(asked, added)?)
}
