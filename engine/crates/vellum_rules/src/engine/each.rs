//! Playing every answer of one decision, each on its own copy of the state.
//!
//! Implements: none. Applies answers as its parent module does.

use crate::casting::OpenPlans;
use crate::continuous::layers;
use crate::decision::{Answers, Choice, Decision, Opt};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::scratch::Scratch;
use crate::state::{Casting, Pending, State};
use crate::table::{Capability, GameTable};

use super::{act, apply, refresh_after_answer, stall_if_full};

/// Takes an answer and the state after it, with the scratch that applied it, and returns whether
/// to go on to the next answer.
pub type Played<'a, L> = &'a mut dyn FnMut(Choice, State<L>, &mut Scratch<L>) -> bool;

/// A cast at its payment question, and the plans it offers.
type CastPlans<L> = (Casting<L>, OpenPlans<L>);

/// Applies each answer to `d`, the decision open in `s`, to a copy of `s`, and calls `f` with the
/// answer and the copy after it, in candidate order, until `f` returns false. `f` may play the
/// copy on with the same scratch.
///
/// Each copy ends as [`apply`] leaves it. [`apply`] searches the payment plans of a cost again
/// for every answer, though, and with twenty mana floating one cost has hundreds of plans and a
/// search takes milliseconds. Here all the plans of a cast or an activation are paid from one
/// search.
pub fn apply_each<L: Layout>(
    mut s: State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
    a: &mut dyn Answers<L>,
    d: &Decision<L>,
    f: Played<'_, L>,
) {
    // Where the search has no room, each copy stalls as [`apply`] would have it.
    let plans = open_plans(&mut s, t, x, d).ok().flatten();
    for choice in (0..d.len()).map(Choice::at) {
        let mut copy = s.clone();
        x.counts.copied();
        let option = d.candidates.option(choice);
        if let (Some((casting, plans)), Some(Opt::Plan(plan))) = (&plans, option) {
            if d.len() > 1 {
                copy.note_choice();
            }
            act(&copy, &mut x.events, d.player, option);
            let done = plans.pay(&mut copy, t, &mut x.events, *casting, plan.into());
            x.events.leave();
            stall_if_full(done, &mut copy, x);
            refresh_after_answer(&mut copy, t, x);
            x.settle_counts();
        } else {
            apply(&mut copy, t, x, a, choice);
        }
        if !f(choice, copy, x) {
            return;
        }
    }
}

/// The cast whose payment plans `d` offers in `s`, and those plans: none for another decision, or
/// where a payment may stop to ask in what order replacement effects change its mana.
fn open_plans<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
    d: &Decision<L>,
) -> Result<Option<CastPlans<L>>, Full> {
    let &Pending::Casting(casting) = s.pending() else {
        return Ok(None);
    };
    let is_plan = |choice| matches!(d.candidates.option(choice), Some(Opt::Plan(_)));
    if !(0..d.len()).map(Choice::at).any(is_plan) || t.can(Capability::ManaReplacementOrder) {
        return Ok(None);
    }
    layers::refresh(s, t, &mut x.events)?;
    let found = OpenPlans::find(s, t, &mut x.events, &casting);
    x.settle_counts();
    Ok(Some((casting, found?)))
}
