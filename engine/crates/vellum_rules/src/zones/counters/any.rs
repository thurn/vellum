//! Removing counters of any kind, and "up to" a number of counters, one counter at a time, from
//! permanents and players, with a question of which kind where there is a choice.
//!
//! See [CR 122.1](https://yawgatog.com/resources/magic-rules/#R1221): "Counters with the
//! same name or description are interchangeable." See
//! [CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d): "If an effect of a spell
//! or ability offers any choices other than choices already made as part of casting the
//! spell, activating the ability, or otherwise putting the spell or ability on the stack, the
//! player announces these while applying the effect." See
//! [CR 609.3](https://yawgatog.com/resources/magic-rules/#R6093): "If an effect attempts to
//! do something impossible, it does only as much as possible."
//!
//! Implements: none. Removes counters as its parent module does (see CR 122.1).

use vellum_card::{Amount, Objects, Players, Recipients};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Shape, Stop};
use crate::casting::parts::pay_player_counter_count;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::Game;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue};
use crate::state::{CounterKind, ObjectRef, State};

/// How many counters of `kind`, or of every kind with none, are on the object in `slot`.
pub(crate) fn on<L: Layout>(s: &State<L>, slot: L::Slot, kind: Option<CounterKind>) -> u64 {
    match kind {
        Some(kind) => s.counters_of(slot, kind).to_i64().unsigned_abs(),
        None => s.counters(slot).total(),
    }
}

/// The replacement effect of stun counters (see [CR 122.1d]): "One or more stun counters on a
/// permanent create a single replacement effect that stops the permanent from untapping. That
/// effect is “If a permanent with a stun counter on it would become untapped, instead remove a
/// stun counter from it.”" Returns whether it had a stun counter, in which case one counter came
/// off (unless removal is prohibited) and the permanent stays tapped.
///
/// [CR 122.1d]: https://yawgatog.com/resources/magic-rules/#R1221d
#[cold]
#[inline(never)]
pub(crate) fn stun_instead_of_untap<L: Layout>(
    s: &mut State<L>,
    t: &crate::table::GameTable,
    sink: &mut crate::replacement::event::Sink<L>,
    permanent: super::Permanent<L>,
) -> Result<bool, Full> {
    let slot = permanent.slot();
    if s.counters_of(slot, CounterKind::Stun).is_zero() {
        return Ok(false);
    }
    let Some(object) = s.current(ObjectRef::from(permanent)) else {
        return Ok(false);
    };
    if crate::continuous::rule_change::permanent_cant_remove_counters(s, t, slot, CounterKind::Stun)
    {
        return Ok(true);
    }
    super::note_removed(s, t, slot, CounterKind::Stun, L::Count::ONE)?;
    let layered = s.layers_read_counters(t, slot, CounterKind::Stun);
    let e = s.remove_counters(object, CounterKind::Stun, L::Count::ONE, layered);
    crate::replacement::event::settle(s, t, sink, e)?;
    crate::continuous::bound::settle_without_counters(s, t, sink, slot, CounterKind::Stun)?;
    Ok(true)
}

/// How many counters of `kind`, or of every kind with none, can be removed from the object in
/// `slot` (excluding kinds barred by [`crate::state::RuleKind::CantRemoveCounters`]).
pub(crate) fn removable<L: Layout>(
    s: &State<L>,
    t: &crate::table::GameTable,
    slot: L::Slot,
    kind: Option<CounterKind>,
) -> u64 {
    if t.rules_of(crate::state::RuleKind::CantRemoveCounters)
        .is_empty()
    {
        return on(s, slot, kind);
    }
    match kind {
        Some(kind) => {
            if crate::continuous::rule_change::permanent_cant_remove_counters(s, t, slot, kind) {
                0
            } else {
                on(s, slot, Some(kind))
            }
        }
        None => CounterKind::ALL
            .iter()
            .copied()
            .filter(|&k| {
                !crate::continuous::rule_change::permanent_cant_remove_counters(s, t, slot, k)
            })
            .map(|k| s.counters_of(slot, k).to_i64().unsigned_abs())
            .sum(),
    }
}

/// The kinds of the counters on the object in `slot` that a removal of `kind` may take, in
/// [`CounterKind::ALL`] order.
pub(super) fn kinds<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    kind: Option<CounterKind>,
) -> impl Iterator<Item = CounterKind> + '_ {
    CounterKind::ALL.iter().copied().filter(move |&k| {
        kind.is_none_or(|kind| kind == k) && s.counters_of(slot, k) > L::Count::ZERO
    })
}

/// The question of which kind of counter to remove next from the object in `slot`
/// ([`Purpose::RemoveCounterKind`]), asked of `player`: one option per kind it has, by its
/// index into [`CounterKind::ALL`], and Done last where the removal may stop (`up_to`).
/// `None` where there is nothing to ask: no counter is left, or only one kind is and the
/// removal may not stop.
pub(crate) fn question<L: Layout>(
    s: &State<L>,
    player: crate::ids::Seat,
    slot: L::Slot,
    kind: Option<CounterKind>,
    up_to: bool,
) -> Result<Option<Decision<L>>, Full> {
    let prompt = Prompt::new(Purpose::RemoveCounterKind);
    Ok(asking(player, kinds(s, slot, kind), up_to, prompt)?
        .map(|d| d.about(Bitboard::single(slot))))
}

/// The question of which of `kinds` to remove a counter of next ([`question`]), as `prompt`
/// asks it of `player`, about no object yet.
pub(super) fn asking<L: Layout>(
    player: crate::ids::Seat,
    kinds: impl Iterator<Item = CounterKind>,
    up_to: bool,
    prompt: Prompt,
) -> Result<Option<Decision<L>>, Full> {
    let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for k in kinds {
        list.push(Opt::Number(L::Count::from(k as u8)))?;
    }
    if list.is_empty() || (list.len() == 1 && !up_to) {
        return Ok(None);
    }
    if up_to {
        list.push(Opt::Done)?;
    }
    debug_assert_eq!(prompt.purpose.shape(), Shape::Mode);
    Ok(Some(Decision::options(
        player,
        DecisionKind::Mode,
        list,
        prompt,
    )))
}

/// The kind an answer to [`question`] names, or `None` for Done.
pub(crate) fn answered<L: Layout>(option: Option<Opt<L>>) -> Option<CounterKind> {
    match option {
        Some(Opt::Number(n)) => CounterKind::ALL
            .get(usize::from(n.to_u8_saturating()))
            .copied(),
        _ => None,
    }
}

/// The only kind of counter a removal of `kind` can take from the object in `slot`, where it
/// has counters of one such kind alone.
pub(crate) fn only_kind<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    kind: Option<CounterKind>,
) -> Option<CounterKind> {
    let mut all = kinds(s, slot, kind);
    let first = all.next()?;
    all.next().is_none().then_some(first)
}

/// The kind of counter a "move a counter" takes from the permanent in `slot`: the only one it
/// has, or the one the controller of the spell or ability chooses among several. `None` where
/// it has no counter.
pub(super) fn chosen_kind<L: Layout>(
    run: &mut Run<'_, '_, L>,
    slot: L::Slot,
) -> Result<Option<CounterKind>, Stop> {
    let Some(player) = run.one(Players::You) else {
        return Ok(None);
    };
    let (game, resolution) = run.resolving();
    // One kind is no choice.
    if let Some(only) = only_kind(game.state, slot, None) {
        return Ok(Some(only));
    }
    let kinds = kinds(game.state, slot, None);
    match asking(player, kinds, false, Prompt::move_counter_kind())? {
        Some(d) => {
            let d = d.about(Bitboard::single(slot));
            let answer = resolution.answer(game, &d)?;
            Ok(answered(d.candidates.option(answer)))
        }
        None => Ok(None),
    }
}

/// [`CounterEffect::RemoveCounters`](vellum_card::CounterEffect::RemoveCounters) of any kind, or "up to"
/// its count: from each permanent `objects` names, in the order they entered the
/// battlefield, one counter at a time, each of the kind the controller of the spell or ability
/// chooses, however many it has, until `count` are removed, none is left or, for "up to", the
/// controller chooses Done. With one kind to take and no "up to", nothing is asked and as
/// many as there are, up to `count`, go at once. Each removal is its own, so "when the last
/// [kind] counter is removed" triggers as it would. The outcome is the counters removed.
#[cold]
#[inline(never)]
pub(crate) fn remove_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    kind: Option<CounterKind>,
    count: Amount,
    up_to: bool,
) -> Result<Outcome<L>, Stop> {
    let count = run.scene().amount(count)?.to_u64();
    let Some(player) = run.one(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    let permanents = run.permanents(objects);
    let total = |s: &State<L>| {
        s.each_token(permanents.slots())
            .sum(|slot| on(s, slot, kind))
    };
    let before = total(run.state());
    let mut left = permanents;
    while let Some(object) = run.state().next_permanent(&mut left) {
        let object = ObjectRef::from(object);
        let mut removed = 0;
        while removed < count {
            let Some(current) = run.state().current(object) else {
                break;
            };
            let slot = current.reference().slot;
            let (game, resolution) = run.resolving();
            let chosen = match question(game.state, player, slot, kind, up_to)? {
                Some(d) => {
                    let c = resolution.answer(game, &d)?;
                    match answered(d.candidates.option(c)) {
                        Some(chosen) => chosen,
                        None => break,
                    }
                }
                None => match only_kind(game.state, slot, kind) {
                    Some(only) => {
                        // One kind and no choice: as many as there are go at once (see CR 609.3).
                        let n = (count - removed).min(on(game.state, slot, Some(only)));
                        remove_counted(game, object, only, n, player)?;
                        break;
                    }
                    None => break,
                },
            };
            remove_counted(game, object, chosen, 1, player)?;
            removed += 1;
        }
    }
    let after = total(run.state());
    Ok(Outcome::of_count(
        permanents.slots(),
        L::Count::try_from_u64(after.abs_diff(before)).ok_or(Full::here())?,
    ))
}

/// [`CounterChoice::RemoveAnyCountersAmong`](vellum_card::CounterChoice::RemoveAnyCountersAmong):
/// the controller picks a permanent of `among` with a counter of `kind` and one is removed,
/// until they choose Done or none is left (see CR 608.2d above). The outcome is the counters
/// removed.
#[cold]
#[inline(never)]
pub(crate) fn remove_among_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    among: Objects,
    kind: CounterKind,
) -> Result<Outcome<L>, Stop> {
    let Some(player) = run.one(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    let mut removed = 0;
    loop {
        let permanents = run.permanents(among);
        let s = run.state();
        let with = (permanents.slots()).filter(|slot| on(s, slot, Some(kind)) > 0);
        if with.is_empty() {
            break;
        }
        let (game, resolution) = run.resolving();
        let prompt = Prompt::remove_counter_each(kind);
        let Some(slot) = choices::pick_or_end(game, resolution, player, with, prompt)? else {
            break;
        };
        let object = game.state.object_ref(slot);
        remove_counted(game, object, kind, 1, player)?;
        removed += 1;
    }
    Ok(Outcome::of(Bitboard::EMPTY, removed)?)
}

/// [`CounterChoice::RemoveUpToAmong`](vellum_card::CounterChoice::RemoveUpToAmong):
/// Stop after at most max removals and report the actual total. Reuses
/// [`Purpose::RemoveCountersAmong`] with Done available at zero, removing only `kind` counters
/// and allowing several removals from one object (see CR 608.2d).
#[cold]
#[inline(never)]
pub(crate) fn remove_up_to_among_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    among: Objects,
    kind: CounterKind,
    max: u8,
) -> Result<Outcome<L>, Stop> {
    if max == 0 {
        return Ok(Outcome::NOTHING);
    }
    let Some(player) = run.one(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    let limit = u64::from(max);
    let mut removed = 0u64;
    while removed < limit {
        let permanents = run.permanents(among);
        let s = run.state();
        let with = permanents
            .slots()
            .filter(|slot| on(s, slot, Some(kind)) > 0);
        if with.is_empty() {
            break;
        }
        let (game, resolution) = run.resolving();
        let prompt = Prompt::new(Purpose::RemoveCountersAmong);
        let Some(slot) = choices::pick_or_end(game, resolution, player, with, prompt)? else {
            break;
        };
        let object = game.state.object_ref(slot);
        let before = on(game.state, slot, Some(kind));
        remove_counted(game, object, kind, 1, player)?;
        let after = if game.state.current(object).is_some() {
            on(game.state, slot, Some(kind))
        } else {
            0
        };
        if after < before {
            removed += before - after;
        } else {
            break;
        }
    }
    Ok(Outcome::of_count(
        Bitboard::EMPTY,
        L::Count::try_from_u64(removed).ok_or(Full::here())?,
    ))
}

/// [`CounterChoice::RemoveAnyKindsAmong`](vellum_card::CounterChoice::RemoveAnyKindsAmong):
/// the controller chooses any number of counters across all kinds from permanents of `among`,
/// one at a time, until they choose Done or none is left (see CR 122.1; see CR 608.2d). The outcome
/// is the actual number of counters removed across all objects.
#[cold]
#[inline(never)]
pub(crate) fn remove_any_kinds_among_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    among: Objects,
) -> Result<Outcome<L>, Stop> {
    let Some(player) = run.one(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    let mut removed = 0u64;
    loop {
        let permanents = run.permanents(among);
        let s = run.state();
        let with = permanents.slots().filter(|slot| on(s, slot, None) > 0);
        if with.is_empty() {
            break;
        }
        let (slot, chosen) = if let Some(only) = s.each_token(with).sole() {
            let (game, resolution) = run.resolving();
            let Some(d) = question(game.state, player, only, None, true)? else {
                break;
            };
            let answer = resolution.answer(game, &d)?;
            let Some(kind) = answered(d.candidates.option(answer)) else {
                break;
            };
            (only, kind)
        } else {
            let (game, resolution) = run.resolving();
            let prompt = Prompt::remove_all_counters_each();
            let Some(slot) = choices::pick_or_end(game, resolution, player, with, prompt)? else {
                break;
            };
            let kind = if let Some(only) = only_kind(game.state, slot, None) {
                only
            } else {
                let Some(d) = question(game.state, player, slot, None, false)? else {
                    continue;
                };
                let answer = resolution.answer(game, &d)?;
                let Some(kind) = answered(d.candidates.option(answer)) else {
                    continue;
                };
                kind
            };
            (slot, kind)
        };
        let game = run.game();
        let object = game.state.object_ref(slot);
        let before = on(game.state, slot, Some(chosen));
        remove_counted(game, object, chosen, 1, player)?;
        if game.state.current(object).is_none() {
            if before > 0 {
                removed += 1;
            }
            continue;
        }
        let after = on(game.state, slot, Some(chosen));
        if after < before {
            removed += before - after;
        } else {
            // Stop if nothing was removed so an automated choice cannot loop forever.
            break;
        }
    }
    Ok(Outcome::of_count(
        Bitboard::EMPTY,
        L::Count::try_from_u64(removed).ok_or(Full::here())?,
    ))
}

/// Every counter kind currently on `slot` with its count, snapshotted before doubling adds any.
pub(super) fn snapshot_counters<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
) -> Vec<(CounterKind, L::Count)> {
    CounterKind::ALL
        .iter()
        .copied()
        .filter_map(|kind| {
            let has = s.counters_of(slot, kind);
            (!has.is_zero()).then_some((kind, has))
        })
        .collect()
}

/// Removes `n` counters of `kind` from `object`.
pub(crate) fn remove_counted<L: Layout>(
    game: &mut Game<'_, L>,
    object: ObjectRef<L>,
    kind: CounterKind,
    n: u64,
    by: crate::ids::Seat,
) -> Result<(), Full> {
    let n = L::Count::try_from_u64(n).ok_or(Full::here())?;
    super::remove_from_object(game, object, kind, n, Some(by))
}

/// [`CounterChoice::DuplicateCounterKind`](vellum_card::CounterChoice::DuplicateCounterKind):
/// "Choose a counter on [to]. Give that permanent or player another counter of that kind."
/// The kinds present on the one permanent or player are read only as the instruction resolves
/// (see CR 608.2d). With none, nothing happens. With one, it is given automatically. With two
/// or more, the controller chooses one with [`Purpose::AddCounterKind`]. One additional counter
/// of that kind is added through the ordinary replacement effects (see CR 122.1).
#[cold]
#[inline(never)]
pub(crate) fn duplicate_kind_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    to: Recipients,
) -> Result<Outcome<L>, Stop> {
    let you = run.resolution().entry.controller();
    let permanent = match to {
        Recipients::Permanents(objects) | Recipients::Both(_, objects) => {
            crate::zones::tokens::stack::sole_permanent(run, objects)
        }
        Recipients::Players(_)
        | Recipients::PlayersWho(..)
        | Recipients::AttackedBy(_)
        | Recipients::RandomOpponent
        | Recipients::TargetAndCreatures(_) => None,
    };
    if let Some(slot) = permanent {
        let (game, resolution) = run.resolving();
        let chosen = if let Some(only) = only_kind(game.state, slot, None) {
            only
        } else {
            let prompt = Prompt::new(Purpose::AddCounterKind);
            let Some(d) = asking(you, kinds(game.state, slot, None), false, prompt)? else {
                return Ok(Outcome::NOTHING);
            };
            let d = d.about(Bitboard::single(slot));
            let answer = resolution.answer(game, &d)?;
            let Some(kind) = answered(d.candidates.option(answer)) else {
                return Ok(Outcome::NOTHING);
            };
            kind
        };
        let Some(perm) = game.state.permanent_at(slot) else {
            return Ok(Outcome::NOTHING);
        };
        let before = on(game.state, slot, Some(chosen));
        super::add(
            game,
            perm,
            chosen,
            L::Count::ONE,
            super::Putter::effect(you),
        )?;
        let added = on(game.state, slot, Some(chosen)).saturating_sub(before);
        return if added == 0 {
            Ok(Outcome::NOTHING)
        } else {
            let added = L::Count::try_from_u64(added).ok_or_else(Full::here)?;
            Ok(Outcome::of_count(Bitboard::single(slot), added))
        };
    }
    let player = match to {
        Recipients::Players(players) | Recipients::Both(players, _) => run.one(players),
        Recipients::Permanents(_)
        | Recipients::PlayersWho(..)
        | Recipients::AttackedBy(_)
        | Recipients::RandomOpponent
        | Recipients::TargetAndCreatures(_) => None,
    };
    let Some(seat) = player else {
        return Ok(Outcome::NOTHING);
    };
    let (game, resolution) = run.resolving();
    let chosen = {
        let mut held = game.state.player_counters(seat).map(|(kind, _)| kind);
        let Some(first) = held.next() else {
            return Ok(Outcome::NOTHING);
        };
        let multiple = held.next().is_some();
        drop(held);
        if multiple {
            let prompt = Prompt::new(Purpose::AddCounterKind);
            let Some(d) = asking(
                you,
                game.state.player_counters(seat).map(|(kind, _)| kind),
                false,
                prompt,
            )?
            else {
                return Ok(Outcome::NOTHING);
            };
            let answer = resolution.answer(game, &d)?;
            let Some(kind) = answered(d.candidates.option(answer)) else {
                return Ok(Outcome::NOTHING);
            };
            kind
        } else {
            first
        }
    };
    let added = super::give_player_counters(game, seat, you, chosen, L::Count::ONE)?;
    if added.is_zero() {
        Ok(Outcome::NOTHING)
    } else {
        Ok(Outcome::of_count(Bitboard::EMPTY, added))
    }
}

/// [`CounterChoice::AddOrRemoveCounterKind`](vellum_card::CounterChoice::AddOrRemoveCounterKind):
/// "Choose a counter on [to]. Remove that counter from that permanent or card or put another of
/// those counters on it." The kinds present on the one permanent or suspended card are read only
/// as the instruction resolves (see CR 608.2d; see
/// [CR 702.62b](https://yawgatog.com/resources/magic-rules/#R70262b)). With none, nothing
/// happens. With one, it is chosen automatically. With two or more, the controller chooses one
/// with [`Purpose::AddCounterKind`]. Then the controller chooses whether to put another counter
/// of that kind on it or remove one with [`Purpose::PutOrRemoveCounter`].
#[cold]
#[inline(never)]
pub(crate) fn add_or_remove_kind_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    to: Recipients,
) -> Result<Outcome<L>, Stop> {
    let you = run.resolution().entry.controller();
    let slot = match to {
        Recipients::Permanents(objects) | Recipients::Both(_, objects) => {
            // The target may also be a suspended card, which is in exile and so is no permanent
            // (see [CR 702.62b](https://yawgatog.com/resources/magic-rules/#R70262b)).
            crate::zones::tokens::stack::sole_permanent(run, objects).or_else(|| {
                let scene = run.scene();
                let card = scene.sole_of(objects, scene.objects(objects));
                card.filter(|&slot| run.state().permanent_at(slot).is_none())
            })
        }
        Recipients::Players(_)
        | Recipients::PlayersWho(..)
        | Recipients::AttackedBy(_)
        | Recipients::RandomOpponent
        | Recipients::TargetAndCreatures(_) => None,
    };
    let Some(slot) = slot else {
        return Ok(Outcome::NOTHING);
    };
    let (game, resolution) = run.resolving();
    let on_battlefield = game.state.permanent_at(slot).is_some();
    if !on_battlefield && game.state.object(slot).zone() != crate::state::Zone::Exile {
        return Ok(Outcome::NOTHING);
    }
    let chosen = if let Some(only) = only_kind(game.state, slot, None) {
        only
    } else {
        let prompt = Prompt::new(Purpose::AddCounterKind);
        let Some(d) = asking(you, kinds(game.state, slot, None), false, prompt)? else {
            return Ok(Outcome::NOTHING);
        };
        let d = d.about(Bitboard::single(slot));
        let answer = resolution.answer(game, &d)?;
        let Some(kind) = answered(d.candidates.option(answer)) else {
            return Ok(Outcome::NOTHING);
        };
        kind
    };
    let prompt = Prompt::new(Purpose::PutOrRemoveCounter).most(chosen as u16);
    let put = choices::yes_no(game, resolution, you, prompt, Bitboard::single(slot))?;
    let before = on(game.state, slot, Some(chosen));
    if let Some(perm) = game.state.permanent_at(slot) {
        if put {
            super::add(
                game,
                perm,
                chosen,
                L::Count::ONE,
                super::Putter::effect(you),
            )?;
        } else {
            super::remove(game, perm, chosen, L::Count::ONE, Some(you))?;
        }
    } else if put {
        let obj = game.state.object_ref(slot);
        let Some(current) = game.state.current(obj) else {
            return Ok(Outcome::NOTHING);
        };
        let e = game
            .state
            .add_counters(current, chosen, L::Count::ONE, false)?;
        game.settle(e)?;
    } else {
        remove_counted(game, game.state.object_ref(slot), chosen, 1, you)?;
    }
    let changed = on(game.state, slot, Some(chosen)).abs_diff(before);
    if changed == 0 {
        Ok(Outcome::NOTHING)
    } else {
        let changed = L::Count::try_from_u64(changed).ok_or_else(Full::here)?;
        Ok(Outcome::of_count(Bitboard::single(slot), changed))
    }
}

/// [`CounterEffect::AddCounterOfChoice`](vellum_card::CounterEffect::AddCounterOfChoice): "Put a flying,
/// lifelink, or +1/+1 counter on it". The controller chooses the kind as the ability resolves
/// (see CR 608.2d above), and no one is asked where there is nothing to put it on
/// (see CR 609.3 above). The outcome is the counter put.
#[cold]
#[inline(never)]
pub(crate) fn add_of_choice_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    offered: &'static [CounterKind],
) -> Result<Outcome<L>, Stop> {
    if run.permanents(objects).slots().is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let you = run.resolution().entry.controller();
    let kind = if offered.is_empty() {
        match kind_on(run, objects, you)? {
            Some(kind) => kind,
            None => return Ok(Outcome::NOTHING),
        }
    } else {
        let (game, resolution) = run.resolving();
        let chosen = choices::number_among(
            game,
            resolution,
            you,
            offered.iter().map(|&kind| kind as u8),
            Prompt::new(Purpose::AddCounterKind),
        )?;
        CounterKind::ALL[usize::from(chosen)]
    };
    Ok(super::add_instruction(
        run,
        objects,
        kind,
        Amount::Fixed(1),
    )?)
}

/// [`CounterChoice::AddCountersOfChoice`](vellum_card::CounterChoice::AddCountersOfChoice):
/// "Put your choice of a +1/+1 counter or two charge counters on up to one other target artifact".
/// The controller chooses which option as the ability resolves (see CR 608.2d above), and no one
/// is asked where there is nothing to put counters on (see CR 609.3 above). The outcome is the
/// counters put.
#[cold]
#[inline(never)]
pub(crate) fn add_counted_of_choice_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    options: &'static [(CounterKind, u8)],
) -> Result<Outcome<L>, Stop> {
    if run.permanents(objects).slots().is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let you = run.resolution().entry.controller();
    let (game, resolution) = run.resolving();
    let chosen = choices::number_among(
        game,
        resolution,
        you,
        options.iter().map(|&(kind, _)| kind as u8),
        Prompt::new(Purpose::AddCounterKind),
    )?;
    let chosen_kind = CounterKind::ALL[usize::from(chosen)];
    let count = options
        .iter()
        .find_map(|&(kind, count)| (kind == chosen_kind).then_some(count))
        .unwrap_or(1);
    Ok(super::add_instruction(
        run,
        objects,
        chosen_kind,
        Amount::Fixed(count),
    )?)
}

/// The kind of counter already on the permanent `objects` names that another is put of: the
/// only one it has, or the one `player` chooses among several. `None` where it has none.
fn kind_on<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    player: crate::ids::Seat,
) -> Result<Option<CounterKind>, Stop> {
    let Some(slot) = crate::zones::tokens::stack::sole_permanent(run, objects) else {
        return Ok(None);
    };
    let (game, resolution) = run.resolving();
    if let Some(only) = only_kind(game.state, slot, None) {
        return Ok(Some(only));
    }
    let kinds = kinds(game.state, slot, None);
    let prompt = Prompt::new(Purpose::AddCounterKind);
    let Some(d) = asking(player, kinds, false, prompt)? else {
        return Ok(None);
    };
    let d = d.about(Bitboard::single(slot));
    let answer = resolution.answer(game, &d)?;
    Ok(answered(d.candidates.option(answer)))
}

/// [`CounterEffect::RemovePlayerCounters`](vellum_card::CounterEffect::RemovePlayerCounters): from each player
/// `players` names, in turn order, `count` counters of `kind`, or of kinds the controller of the
/// spell or ability chooses one at a time, as [`remove_instruction`] takes them from a permanent
/// (see [CR 122.1]): "A counter is a marker placed on an object or player". Each removal is told
/// with the total left, as paying counters is. The outcome is the counters removed.
///
/// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
#[cold]
#[inline(never)]
pub(crate) fn remove_player_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    kind: Option<CounterKind>,
    count: Amount,
    up_to: bool,
) -> Result<Outcome<L>, Stop> {
    let count = run.scene().amount(count)?.to_u64();
    let Some(chooser) = run.one(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    let mut total = 0;
    for player in run.in_turn_order(players) {
        let mut removed = 0;
        while removed < count {
            let (game, resolution) = run.resolving();
            let held = |k: &CounterKind| kind.is_none_or(|kind| kind == *k);
            let kinds: Vec<CounterKind> = (game.state.player_counters(player))
                .map(|(kind, _)| kind)
                .filter(held)
                .collect();
            let prompt = Prompt::remove_counter_of(player);
            let (chosen, n) = match asking(chooser, kinds.iter().copied(), up_to, prompt)? {
                Some(d) => {
                    let c = resolution.answer(game, &d)?;
                    match answered(d.candidates.option(c)) {
                        Some(chosen) => (chosen, 1),
                        None => break,
                    }
                }
                // One kind and no choice: as many as there are go at once (see CR 609.3).
                None => match kinds.as_slice() {
                    [only] => {
                        let held = game.state.player_counters_of(player, *only).to_u64();
                        (*only, (count - removed).min(held))
                    }
                    _ => break,
                },
            };
            let taken = L::Count::try_from_u64(n).ok_or(Full::here())?;
            pay_player_counter_count(game.state, game.table, game.sink, player, chosen, taken)?;
            removed += n;
        }
        total += removed;
    }
    Ok(Outcome::of_count(
        Bitboard::EMPTY,
        L::Count::try_from_u64(total).ok_or(Full::here())?,
    ))
}

/// [`CounterEffect::RemoveAllCountersFrom`](vellum_card::CounterEffect::RemoveAllCountersFrom): every counter of
/// every kind leaves each permanent ([`super::remove_all_instruction`]) and each player, in turn
/// order, that `from` names (see [CR 122.1]): "A counter is a marker placed on an object or player".
/// What a player has that is no counter, such as speed or the initiative, stays. Each kind a player
/// loses is told with none left, as paying counters is. The outcome is the counters removed.
///
/// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
#[cold]
#[inline(never)]
pub(crate) fn remove_all_from<L: Layout>(
    run: &mut Run<'_, '_, L>,
    from: Recipients,
) -> Result<Outcome<L>, Full> {
    let (players, objects) = match from {
        Recipients::Players(players) => (Some(players), None),
        Recipients::Permanents(objects) => (None, Some(objects)),
        Recipients::Both(players, objects) => (Some(players), Some(objects)),
        Recipients::AttackedBy(_)
        | Recipients::PlayersWho(..)
        | Recipients::RandomOpponent
        | Recipients::TargetAndCreatures(_) => {
            unreachable!("the definition check refuses counters removed from these")
        }
    };
    let mut outcome = Outcome::NOTHING;
    if let Some(objects) = objects {
        outcome = super::remove_all_instruction(run, objects)?;
    }
    if let Some(players) = players {
        for player in run.in_turn_order(players) {
            let held: Vec<(CounterKind, L::Count)> = run.state().player_counters(player).collect();
            for (kind, count) in held {
                let game = run.game();
                pay_player_counter_count(game.state, game.table, game.sink, player, kind, count)?;
                outcome = outcome.with(Outcome::of_count(Bitboard::EMPTY, count))?;
            }
        }
    }
    Ok(outcome)
}
