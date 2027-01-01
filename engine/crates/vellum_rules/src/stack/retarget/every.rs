//! Finding legal completions when several targets of a spell can change.
//!
//! Implements: none. Carries out CR 115.7a and CR 115.7e.

use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::casting::{self, NewTargets, TargetSet};
use crate::fixed::Full;
use crate::interpret::Run;
use crate::layout::{Layout, Queue as _};
use crate::objects::copy::choose_target;
use crate::replacement::event::Sink;
use crate::state::{StackEntry, State, Target, TargetPlace};
use crate::table::GameTable;
use crate::zones::tokens::stack::split_one;
use vellum_kernel::stacks::TokenMultiplicity as _;

use super::{Changed, note};

/// [`TargetChange::ChangeEveryTarget`](vellum_card::TargetChange::ChangeEveryTarget): every
/// target is changed to another legal target, or none is (see [CR 115.7a]): "If all the targets
/// aren't changed to other legal targets, none of them are changed." Each target is chosen in
/// turn, among those alone that still leave each later target one to change to.
///
/// [CR 115.7a]: https://yawgatog.com/resources/magic-rules/#R1157a
#[cold]
#[inline(never)]
pub(super) fn change_every_target<L: Layout>(
    run: &mut Run<'_, '_, L>,
    mut place: usize,
) -> Result<Changed<L>, Stop> {
    let you = run.you();
    let count = run.state().stack()[place].targets.len();
    let mut new_targets = NewTargets::NONE;
    for index in 0..count {
        let (game, resolution) = run.resolving();
        let (able, _) = completing(game.state, game.table, place, index, Changes::All)?;
        // Only the first target can find none: each later choice was made leaving it one.
        if able.is_empty() {
            debug_assert_eq!(index, 0, "a choice that leaves a later target none");
            return Ok(None);
        }
        let at = TargetPlace::new(index);
        let target = game.state.stack()[place].targets.as_slice()[index];
        let prompt = Prompt::new(Purpose::ChangeTarget).most(1);
        let before = game.state.stack_places();
        let new = choose_target(game, resolution, you, target, None, able, prompt, &mut [])?;
        note(game.state, new, &before, &mut place, &mut new_targets);
        game.state.set_stack_target(place, at, new);
    }
    Ok((count > 0).then_some((place, new_targets)))
}

/// Whether all targets must change or each may be left as it is.
#[derive(Clone, Copy)]
pub(super) enum Changes<'a, L: Layout> {
    All,
    /// Holds the entry as it was before any of its targets changed.
    Any(&'a StackEntry<L>),
}

impl<L: Layout> Changes<'_, L> {
    /// The possible replacements and whether the current target may be kept.
    fn choices(
        self,
        s: &mut State<L>,
        t: &GameTable,
        place: usize,
        index: usize,
    ) -> (TargetSet<L>, bool) {
        match self {
            Self::All => (open_to(s, t, place, index).unwrap_or_else(empty), false),
            Self::Any(original) => {
                casting::choose_new_at(s, t, place, TargetPlace::new(index), original)
            }
        }
    }
}

fn empty<L: Layout>() -> TargetSet<L> {
    TargetSet {
        objects: Bitboard::EMPTY,
        players: crate::PlayerSet::NOBODY,
        abilities: 0,
    }
}

/// The options for the target at `index` that leave a legal choice for every later target.
/// The stack's targets are restored before returning.
pub(super) fn completing<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    place: usize,
    index: usize,
    changes: Changes<'_, L>,
) -> Result<(TargetSet<L>, bool), Full> {
    let (candidates, keep) = changes.choices(s, t, place, index);
    if index + 1 == s.stack()[place].targets.len() {
        return Ok((candidates, keep));
    }
    let keep = keep && can_change_from(s, t, place, index + 1, changes)?;
    let mut able = empty();
    let spec = s.stack()[place].targets.as_slice()[index].spec();
    let players = s.players_in_turn_order(candidates.players);
    for slot in candidates.objects.one_per_stack().sorted(|slot| slot) {
        let new = Target::object(spec, s.object_ref(slot));
        if leaves_a_change(s, t, place, index, new, changes)? {
            able.objects.insert(slot);
        }
    }
    for player in players {
        if leaves_a_change(s, t, place, index, Target::player(spec, player), changes)? {
            able.players.insert(player);
        }
    }
    let mut abilities = candidates.abilities;
    while abilities != 0 {
        let entry = abilities.trailing_zeros() as usize;
        abilities &= abilities - 1;
        if leaves_a_change(s, t, place, index, Target::ability(spec, entry), changes)? {
            able.abilities |= 1 << entry;
        }
    }
    Ok((able, keep))
}

/// The legal targets other than its own for the target at `index`, as though no later target
/// stood in its way: each of them changes too, so what it names now is no bar to this one, and
/// two targets may trade places. The later targets are left as they were when this returns.
fn open_to<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    place: usize,
    index: usize,
) -> Option<TargetSet<L>> {
    let targets = s.stack()[place].targets.len();
    let old = s.stack()[place].targets.as_slice()[index];
    // Each later target names this one's old target meanwhile, which is excluded in any case.
    let mut held = Vec::new();
    for later in index + 1..targets {
        let kept = s.stack()[place].targets.as_slice()[later];
        let stand_in = if let Some(object) = old.as_object() {
            Target::object(kept.spec(), object)
        } else if let Some(player) = old.as_player() {
            Target::player(kept.spec(), player)
        } else {
            continue;
        };
        held.push((later, kept));
        s.set_stack_target(place, TargetPlace::new(later), stand_in);
    }
    let candidates = casting::changed_targets(s, t, place, TargetPlace::new(index), index);
    for &(later, kept) in &held {
        s.set_stack_target(place, TargetPlace::new(later), kept);
    }
    candidates
}

/// Whether, with the target at `index` changed to `new`, every later target can be changed too. Of
/// a stack of identical tokens, one is parted from the rest to be the target, as it is once chosen
/// ([`choose_target`]), so that a later target may still name another.
fn leaves_a_change<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    place: usize,
    index: usize,
    new: Target<L>,
    changes: Changes<'_, L>,
) -> Result<bool, Full> {
    let at = TargetPlace::new(index);
    if L::Multiplicity::SUPPORTED
        && let Some(object) = new.as_object()
        && s.multiplicity(object.slot) > 1
    {
        let mut parted = s.clone();
        let one = split_one(&mut parted, &mut Sink::off(), object.slot)?;
        let new = Target::object(new.spec(), parted.object_ref(one));
        let place = parted.stack_place_since(&s.stack_places(), place);
        parted.set_stack_target(place, at, new);
        return can_change_from(&mut parted, t, place, index + 1, changes);
    }
    let old = s.stack()[place].targets.as_slice()[index];
    s.set_stack_target(place, at, new);
    let left = can_change_from(s, t, place, index + 1, changes);
    s.set_stack_target(place, at, old);
    left
}

/// Whether the targets from `index` on can all be decided, given the earlier choices.
/// Stop at the first completion, trying to keep the existing target first when allowed.
fn can_change_from<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    place: usize,
    index: usize,
    changes: Changes<'_, L>,
) -> Result<bool, Full> {
    let (candidates, keep) = changes.choices(s, t, place, index);
    if index + 1 == s.stack()[place].targets.len() {
        return Ok(keep || !candidates.is_empty());
    }
    if keep && can_change_from(s, t, place, index + 1, changes)? {
        return Ok(true);
    }
    let spec = s.stack()[place].targets.as_slice()[index].spec();
    for slot in candidates.objects.one_per_stack().sorted(|slot| slot) {
        let new = Target::object(spec, s.object_ref(slot));
        if leaves_a_change(s, t, place, index, new, changes)? {
            return Ok(true);
        }
    }
    for player in s.players_in_turn_order(candidates.players) {
        if leaves_a_change(s, t, place, index, Target::player(spec, player), changes)? {
            return Ok(true);
        }
    }
    let mut abilities = candidates.abilities;
    while abilities != 0 {
        let entry = abilities.trailing_zeros() as usize;
        abilities &= abilities - 1;
        if leaves_a_change(s, t, place, index, Target::ability(spec, entry), changes)? {
            return Ok(true);
        }
    }
    Ok(false)
}
