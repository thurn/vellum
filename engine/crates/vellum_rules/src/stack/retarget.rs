//! Changing the targets of a spell or ability on the stack ([CR 115.7]): "Some effects allow a
//! player to change the target(s) of a spell or ability, and other effects allow a player to
//! choose new targets for a spell or ability."
//!
//! [`StackEffect::ChangeTargets`] names the spell or ability (a target of the resolving
//! ability) and how its targets change ([`TargetChange`]). The resolving ability's controller
//! makes every choice. Each target's candidates are those its spec can choose now, read for
//! the entry as it chose them ([`casting::changed_targets`]), and each new target becomes a
//! target, so "becomes the target" abilities trigger (see CR 603.2e). An effect about any number
//! of spells and abilities is [`any`]'s.
//!
//! Implements: CR 115.7
//!
//! [CR 115.7]: https://yawgatog.com/resources/magic-rules/#R1157
//! [`StackEffect::ChangeTargets`]: vellum_card::StackEffect::ChangeTargets

mod any;
mod every;
mod greatest;
mod random;

pub(crate) use any::any_others_instruction;
pub(crate) use greatest::by_greatest_reveal;

use vellum_card::{Filter, Objects, TargetChange, Types, Words};
use vellum_kernel::filter::Evaluate as _;

use crate::bitboard::Bitboard;
use crate::card::{Flow, Prompt, Purpose};
use crate::casting::{self, NewTargets, TargetSet};
use crate::decision::Opt;
use crate::ids::Seat;
use crate::interpret::Run;
use crate::layout::{Layout, Queue as _};
use crate::objects::copy::{choose_target, option_of};
use crate::replacement::event::EventKind;
use crate::state::{State, Target, TargetPlace, Zone, placed};
use crate::table::Capability;

/// [`StackEffect::ChangeTargets`](vellum_card::StackEffect::ChangeTargets): changes the targets
/// of the spell or ability `of` names as `how` says. A spell or ability that has left the
/// stack, or whose targets can't change as `how` requires, is left as it is.
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    of: Objects,
    how: TargetChange,
) -> Flow {
    // Read first: "those", as the copies are, is what the instruction before did.
    let place = entry_place(run, of);
    run.carry_out_or_nothing(None)?;
    let Some(place) = place else {
        return Ok(());
    };
    let before = NewTargets::of(run.state(), &run.state().stack()[place]);
    let mut chooser_of_new = run.you();
    let changed = match how {
        TargetChange::ChangeTheTarget => change_every_target(run, place)?,
        // "The new target must be a player": the one player all of its targets are, to another
        // player who is legal for the spell, as its controller judges (see CR 115.7a).
        TargetChange::ChangeTheTargetToPlayer => change_common_target(run, place, &|_, set| {
            set.objects = Bitboard::EMPTY;
            set.abilities = 0;
        })?,
        TargetChange::ChangeSingleTargetToAnotherCreature { must_target_this } => {
            change_creature_target(run, place, must_target_this)?
        }
        TargetChange::ChangeEveryTarget => every::change_every_target(run, place)?,
        TargetChange::ChooseNew => choose_new_targets(run, run.you(), place, &mut [])?,
        TargetChange::ChooseNewBy(by) => {
            let Some(by) = run.one(by) else {
                return Ok(());
            };
            chooser_of_new = by;
            choose_new_targets(run, by, place, &mut [])?
        }
        TargetChange::ReselectAtRandomExcluding(excluding) => {
            random::reselect(run, place, Some(excluding))?
        }
        TargetChange::ReselectAtRandom => random::reselect(run, place, None)?,
        TargetChange::ChangeOneTo(to) => {
            let to = run.scene().objects(to);
            change_one_to(run, place, to)?
        }
        TargetChange::ChangeAllTo(to) => {
            let to = run.scene().objects(to);
            change_all_to(run, place, to)
        }
    };
    let chooser = if matches!(
        how,
        TargetChange::ReselectAtRandom | TargetChange::ReselectAtRandomExcluding(_)
    ) {
        Chooser::Chance
    } else {
        Chooser::Player(chooser_of_new, None)
    };
    settle(run, &before, changed, chooser)
}

/// Who chose the new targets that [`settle`] is told of.
#[derive(Clone, Copy)]
enum Chooser {
    /// Nobody: they were chosen at random.
    Chance,
    /// This player, and the permanents the filter accepts don't trigger on it.
    Player(Seat, Option<&'static Filter>),
}

/// Carries out what follows from `changed`, a change of the targets of an entry whose targets were
/// `before`: what is chosen now becomes a target, and `chooser` chose it.
fn settle<L: Layout>(
    run: &mut Run<'_, '_, L>,
    before: &NewTargets<L>,
    changed: Changed<L>,
    chooser: Chooser,
) -> Flow {
    let Some((place, new_targets)) = changed else {
        return Ok(());
    };
    run.count_as_done();
    let game = run.game();
    crate::stack::trigger::spell_targets::changed(game.state, game.table, place)?;
    // See CR 603.2e: "These trigger only at the time the named event happens—they don’t trigger
    // if that state already exists or retrigger if it persists." Each new target becomes a target
    // now, but not one that another of the targets already was.
    let new_targets = new_targets.without(before);
    if !new_targets.is_empty() && game.table.listens_anywhere().hears(EventKind::Targeted) {
        casting::targeted(game.state, game.table, place, &new_targets)?;
    }
    if let Chooser::Player(player, silent) = chooser
        && game.table.can(Capability::WatchesStack)
    {
        let you = run.you();
        let game = run.game();
        let silent = silent.map_or(Bitboard::EMPTY, |silent| {
            (game.state.in_zone(Zone::Battlefield))
                .filter(|slot| silent.matches(game.state, game.table, slot, you, &Words::NONE))
        });
        casting::targets_chosen(game.state, game.table, place, player, silent)?;
    }
    Ok(())
}

/// A change made: the changed entry's place on the stack after it, and what became
/// its targets. None when nothing changed.
type Changed<L> = Option<(usize, NewTargets<L>)>;

/// The place on the stack of the spell or ability `of` names, counted from the bottom: a
/// spell by its object, an activated or triggered ability by its place. None once it has
/// left the stack.
fn entry_place<L: Layout>(run: &Run<'_, '_, L>, of: Objects) -> Option<usize> {
    let scene = run.scene();
    let s = run.state();
    if let Some(slot) = scene.objects(of).min(|slot| slot) {
        return s.spell_stack_position(slot);
    }
    let abilities = scene.abilities(of);
    let place = usize::try_from(abilities.trailing_zeros()).ok()?;
    (abilities != 0 && place < s.stack().len()).then_some(place)
}

/// The options a target is changed among: nothing to choose when there are none.
pub(crate) fn is_empty<L: Layout>(set: &TargetSet<L>) -> bool {
    set.objects.is_empty() && set.players.is_empty() && set.abilities == 0
}

/// Notes `target`, a new target of the entry at `place`, among those that became targets, and moves
/// `place` up past an entry the choice peeled off a batch below it. Returns the place of an entry
/// peeled off.
fn note<L: Layout>(
    s: &State<L>,
    target: Target<L>,
    depth: usize,
    place: &mut usize,
    new_targets: &mut NewTargets<L>,
) -> Option<usize> {
    let mut peeled = None;
    if s.stack().len() > depth {
        let inserted = target
            .as_object()
            .and_then(|r| s.spell_stack_position(r.slot))
            .or_else(|| match target.as_ability() {
                Some(crate::state::AbilityTarget::At(at)) => Some(at),
                _ => None,
            });
        if inserted.is_some_and(|inserted| inserted <= *place) {
            *place += 1;
        }
        peeled = inserted;
    }
    if let Some(r) = target.as_object() {
        new_targets.objects.insert(r.slot);
    } else if let Some(player) = target.as_player() {
        new_targets.players.insert(player);
    }
    peeled
}

/// "Change the target of [spell]" ([CR 115.7a]): "each target can be changed only to another
/// legal target. If a target can't be changed to another legal target, the original target
/// is unchanged, even if the original target is itself illegal by then. If all the targets
/// aren't changed to other legal targets, none of them are changed." Every target must
/// change, so the player is not offered to keep one.
///
/// [CR 115.7a]: https://yawgatog.com/resources/magic-rules/#R1157a
fn change_every_target<L: Layout>(
    run: &mut Run<'_, '_, L>,
    place: usize,
) -> Result<Changed<L>, crate::card::Stop> {
    let (game, _) = run.resolving();
    let count = game.state.stack()[place].targets.len();
    if count > 1 && all_same_target(game.state.stack()[place].targets.as_slice()) {
        return change_common_target(run, place, &|_, _| {});
    }
    // Targets that differ may be linked, as "target creature that player controls" is, so that
    // one can change only once an earlier one has.
    every::change_every_target(run, place)
}

/// Changes the one object or player that every instance of "target" of the spell at `place`
/// chose to another that all of them can legally become, among those `narrow` leaves. With
/// none, nothing changes (see CR 115.7a).
fn change_common_target<L: Layout>(
    run: &mut Run<'_, '_, L>,
    mut place: usize,
    narrow: &dyn Fn(&State<L>, &mut TargetSet<L>),
) -> Result<Changed<L>, crate::card::Stop> {
    let you = run.you();
    let (game, resolution) = run.resolving();
    let count = game.state.stack()[place].targets.len();
    let Some(mut common) = casting::changed_targets(
        game.state,
        game.table,
        place,
        TargetPlace::new(0),
        usize::MAX,
    ) else {
        return Ok(None);
    };
    for at in (1..count).map(TargetPlace::new) {
        let Some(set) = casting::changed_targets(game.state, game.table, place, at, usize::MAX)
        else {
            return Ok(None);
        };
        common.objects &= set.objects;
        common.players = common.players.filter(|p| set.players.contains(p));
        common.abilities &= set.abilities;
    }
    narrow(game.state, &mut common);
    if is_empty(&common) {
        return Ok(None);
    }
    let prompt = Prompt::new(Purpose::ChangeTarget).most(1);
    let first = game.state.stack()[place].targets.as_slice()[0];
    let depth = game.state.stack().len();
    let mut new_targets = NewTargets::NONE;
    let new = choose_target(game, resolution, you, first, None, common, prompt, &mut [])?;
    note(game.state, new, depth, &mut place, &mut new_targets);
    for at in (0..count).map(TargetPlace::new) {
        let target = game.state.stack()[place].targets.as_slice()[at.index()];
        let updated = if let Some(r) = new.as_object() {
            let t = Target::object(target.spec(), r);
            if target.chosen_for().is_some() {
                t.for_opponent(game.state.controller(r.slot))
            } else {
                t
            }
        } else if let Some(player) = new.as_player() {
            Target::player(target.spec(), player)
        } else if let Some(crate::state::AbilityTarget::At(at_place)) = new.as_ability() {
            Target::ability(target.spec(), at_place)
        } else {
            new
        };
        game.state.set_stack_target(place, at, updated);
    }
    Ok(Some((place, new_targets)))
}

/// "If target spell has only one target and that target is a creature, change that spell's
/// target to another creature" ([`TargetChange::ChangeSingleTargetToAnotherCreature`]). One
/// creature chosen for several instances of "target" is one target (see CR 115.9c).
#[cold]
#[inline(never)]
fn change_creature_target<L: Layout>(
    run: &mut Run<'_, '_, L>,
    place: usize,
    must_target_this: bool,
) -> Result<Changed<L>, crate::card::Stop> {
    let this = run.scene().objects(Objects::This);
    let you = run.you();
    let targets = run.state().stack()[place].targets.as_slice();
    if targets.is_empty() || !all_same_target(targets) {
        return Ok(None);
    }
    let Some(old) = targets[0].as_object() else {
        return Ok(None);
    };
    let (game, _) = run.resolving();
    let creature = |s: &State<L>, slot: L::Slot| {
        s.permanent_at(slot).is_some()
            && Filter::Types(Types::CREATURE).matches(s, game.table, slot, you, &Words::NONE)
    };
    if !game.state.is_current(old)
        || !creature(game.state, old.slot)
        || must_target_this && !this.contains(old.slot)
    {
        return Ok(None);
    }
    let table = game.table;
    change_common_target(run, place, &|s, set| {
        set.players = crate::PlayerSet::NOBODY;
        set.abilities = 0;
        set.objects = set.objects.filter(|slot| {
            slot != old.slot
                && s.permanent_at(slot).is_some()
                && Filter::Types(Types::CREATURE).matches(s, table, slot, you, &Words::NONE)
        });
    })
}

/// "You may choose new targets for [spell]" ([CR 115.7d]): "the player may leave any number of
/// the targets unchanged, even if those targets would be illegal. If the player chooses to
/// change some or all of the targets, the new targets must be legal". Each target in the
/// order chosen by `chooser`, kept with the first option or changed to another. What is legal is
/// read for the entry's own controller, whoever chooses. `waiting` are the places of
/// other entries, which move up past an entry a choice peels off a batch below them.
///
/// [CR 115.7d]: https://yawgatog.com/resources/magic-rules/#R1157d
fn choose_new_targets<L: Layout>(
    run: &mut Run<'_, '_, L>,
    chooser: Seat,
    mut place: usize,
    waiting: &mut [usize],
) -> Result<Changed<L>, crate::card::Stop> {
    let prompt = Prompt::new(Purpose::Retarget).most(1);
    let count = run.state().stack()[place].targets.len();
    let mut new_targets = NewTargets::NONE;
    let mut changed = false;
    for at in (0..count).map(TargetPlace::new) {
        let (game, resolution) = run.resolving();
        let (others, keep) = every::completing(
            game.state,
            game.table,
            place,
            at.index(),
            every::Changes::Any,
        )?;
        if others.is_empty() {
            debug_assert!(
                keep || !changed,
                "an earlier choice must leave a legal completion"
            );
            continue;
        }
        let target = game.state.stack()[place].targets.as_slice()[at.index()];
        let kept = keep.then(|| option_of(target));
        let depth = game.state.stack().len();
        let new = choose_target(
            game,
            resolution,
            chooser,
            target,
            kept,
            others,
            prompt,
            &mut [],
        )?;
        if new != target {
            changed = true;
            if let Some(peeled) = note(game.state, new, depth, &mut place, &mut new_targets) {
                any::move_past(waiting, peeled);
            }
            game.state.set_stack_target(place, at, new);
        }
    }
    Ok(changed.then_some((place, new_targets)))
}

/// "Change a target of [spell] to [object]" ([CR 115.7b]): "the process described in rule
/// 115.7a is followed, except that only one of those targets may be changed". Only a target
/// that `to` is a legal new target for can change. Where several can, the player picks which
/// one.
///
/// [CR 115.7b]: https://yawgatog.com/resources/magic-rules/#R1157b
fn change_one_to<L: Layout>(
    run: &mut Run<'_, '_, L>,
    place: usize,
    to: Bitboard<L::Slot>,
) -> Result<Changed<L>, crate::card::Stop> {
    let Some(slot) = to.min(|slot| slot) else {
        return Ok(None);
    };
    let you = run.you();
    let (game, resolution) = run.resolving();
    let entry = &game.state.stack()[place];
    let mut may_change: L::Queue<TargetPlace, 8> = Default::default();
    let mut current = TargetSet {
        objects: Bitboard::EMPTY,
        players: crate::PlayerSet::NOBODY,
        abilities: 0,
    };
    for (at, target) in placed(entry.targets.as_slice()) {
        let can = casting::changed_targets(game.state, game.table, place, at, usize::MAX)
            .is_some_and(|set| set.objects.contains(slot));
        if can {
            may_change.push(at)?;
            current_insert(&mut current, target);
        }
    }
    let at = match may_change.len() {
        0 => return Ok(None),
        1 => may_change.as_slice()[0],
        _ => {
            // The count says how many targets could change, so that the prompt is worded as a
            // choice of which one ("Choose a target to change."), not of its new target.
            let prompt = Prompt::new(Purpose::ChangeTarget)
                .count(u16::try_from(may_change.len()).unwrap_or(u16::MAX))
                .most(1);
            let picked =
                crate::interpret::choices::retarget(game, resolution, you, None, current, prompt)?;
            let targets = game.state.stack()[place].targets.as_slice();
            *may_change
                .as_slice()
                .iter()
                .find(|at| option_of(targets[at.index()]) == picked)
                .expect("the target picked")
        }
    };
    let target = game.state.stack()[place].targets.as_slice()[at.index()];
    let mut new = Target::object(target.spec(), game.state.object_ref(slot));
    if target.chosen_for().is_some() {
        new = new.for_opponent(game.state.controller(slot));
    }
    game.state.set_stack_target(place, at, new);
    let new_targets = NewTargets {
        objects: Bitboard::single(slot),
        ..NewTargets::NONE
    };
    Ok(Some((place, new_targets)))
}

/// Whether `targets` has at least one entry and every entry names the same target.
fn all_same_target<L: Layout>(targets: &[Target<L>]) -> bool {
    let Some(first) = targets.first() else {
        return false;
    };
    let first = option_of(*first);
    targets[1..].iter().all(|t| option_of(*t) == first)
}

/// "Change the target of [spell] to [object]" ([CR 115.7a]): every target changes to `to`, or
/// none does if `to` is gone or can't legally be every target of the spell.
///
/// [CR 115.7a]: https://yawgatog.com/resources/magic-rules/#R1157a
fn change_all_to<L: Layout>(
    run: &mut Run<'_, '_, L>,
    place: usize,
    to: Bitboard<L::Slot>,
) -> Changed<L> {
    let slot = to.min(|slot| slot)?;
    let (game, _) = run.resolving();
    let count = game.state.stack()[place].targets.len();
    let all_can_become = count > 0
        && (0..count).all(|at| {
            casting::changed_targets(
                game.state,
                game.table,
                place,
                TargetPlace::new(at),
                usize::MAX,
            )
            .is_some_and(|set| set.objects.contains(slot))
        });
    if !all_can_become {
        return None;
    }
    let obj_ref = game.state.object_ref(slot);
    let controller = game.state.controller(slot);
    for at in (0..count).map(TargetPlace::new) {
        let target = game.state.stack()[place].targets.as_slice()[at.index()];
        let mut new = Target::object(target.spec(), obj_ref);
        if target.chosen_for().is_some() {
            new = new.for_opponent(controller);
        }
        game.state.set_stack_target(place, at, new);
    }
    let new_targets = NewTargets {
        objects: Bitboard::single(slot),
        ..NewTargets::NONE
    };
    Some((place, new_targets))
}

/// Adds `target` to `set`, as the option that names it.
fn current_insert<L: Layout>(set: &mut TargetSet<L>, target: Target<L>) {
    let option = option_of(target);
    if let Opt::Object(slot) = option {
        set.objects.insert(slot);
    } else if let Opt::Player(player) = option {
        set.players.insert(player);
    } else if let Opt::Ability(place) = option {
        let place: usize = place.into();
        if place < 64 {
            set.abilities |= 1 << place;
        }
    }
}
