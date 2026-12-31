//! Nonmana additional costs paid any number of times: squad's
//! ([`vellum_card::CastingOption::SquadCost`]), "Squad—Exile four cards from your graveyard." and
//! "Squad—{1}, Discard a card.", and replicate's of chosen objects
//! ([`vellum_card::CastingOption::replicate_paying`]), "Replicate—Tap an untapped Dalek you
//! control." The caster pays the nonmana parts once for each announced payment (see CR 702.157a,
//! see CR 702.56a, see CR 601.2h), all of them together, so paying twice exiles eight cards at
//! once, discards two cards at once or taps two Daleks at once. "Squad" below stands for either
//! keyword.
//! `casting::replicate` pays a replicate cost of counters itself.
//!
//! Implements: none. Pays the repeated additional cost that `casting::replicate` announces.
//!
//! The chosen part is not among [`Face::cost_parts`], because how often it is paid is known only
//! once the squad count is announced. It has an index of its own, [`PART`], and is paid after
//! mana and escalate, before the spell's other parts.

use crate::bitboard::Bitboard;
use crate::card::{
    AbilityKind, CastingOption, Castings, Chosen, CostAction, CostPart, Face, Measure,
};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::game::{Game, life};
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::mana::toll::Toll;
use crate::replacement::event::Sink;
use crate::state::{Casting, CounterKind, PayingObjects, StackEntry, StackItem, State, Zone};
use crate::table::{Capability, GameTable};
use crate::zones::tokens::stack::split_one;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::super::splice;
use super::{
    ask_for_objects, candidates, other_parts_payable, pay, pay_player_counter_count, pay_with_all,
    step_count,
};

/// The index the casting steps give the chosen nonmana squad part of a spell, past any it prints
/// and beside escalate's.
pub(in crate::casting) const PART: u8 = u8::MAX - 5;

/// Whether the spell on top of the stack is paying a nonmana squad cost at `index`.
#[inline]
pub(super) const fn is(index: u8) -> bool {
    index == PART
}

/// The parts of the nonmana squad cost printed on `face`, or of its replicate cost of chosen
/// objects, or the removal of a counter that lowers its cost each time
/// ([`CastingOption::RemoveCountersForReduction`]), if it has any of them.
fn parts_of(face: &Face) -> Option<&'static [CostPart]> {
    face.casting.iter().find_map(|option| {
        if let CastingOption::SquadCost(cost)
        | CastingOption::RemoveCountersForReduction { counter: cost, .. } = option
        {
            Some(cost.parts())
        } else if let CastingOption::Replicate {
            parts: parts @ [CostPart::Chosen(..)],
            ..
        } = *option
        {
            Some(parts)
        } else {
            None
        }
    })
}

/// The object-choosing part of `face`'s nonmana squad cost, if it has one.
fn chosen_part(face: &Face) -> Option<&'static CostPart> {
    parts_of(face)?
        .iter()
        .find(|part| matches!(part, CostPart::Chosen(..)))
}

/// The chosen part of `entry`'s nonmana squad cost, for the step that pays it.
#[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
pub(super) fn listed<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> Option<&'static CostPart> {
    let StackItem::Spell { card, face, .. } = entry.item else {
        return None;
    };
    chosen_part(t.def(card).face(face))
}

/// Whether `face` has a nonmana squad cost whose objects a mana ability could consume.
pub(in crate::casting) fn shares_permanent_or_cards(t: &GameTable, face: &Face) -> bool {
    t.can(Capability::Replicate)
        && parts_of(face).is_some_and(|parts| {
            parts.iter().any(|part| {
                part.requires_permanent()
                    || part.takes_from(Zone::Hand)
                    || part.takes_from(Zone::Graveyard)
            })
        })
}

/// Whether `face` has a replicate or nonmana squad cost that taps chosen permanents, which a mana
/// ability could tap first.
pub(in crate::casting) fn taps(t: &GameTable, face: &Face) -> bool {
    t.can(Capability::Replicate)
        && matches!(
            chosen_part(face),
            Some(CostPart::Chosen(CostAction::Tap, _))
        )
}

/// Whether `face` has a cost paid any number of times that removes counters, which a mana ability
/// could take first.
pub(in crate::casting) fn removes_counters(face: &Face) -> bool {
    chosen_part(face).is_some_and(CostPart::removes_counters_among)
}

/// The graveyard cards reserved for `entry`'s announced nonmana squad cost while delve runs, so
/// delve cannot exile cards needed to pay squad (see CR 601.2h).
#[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
pub(in crate::casting) fn graveyard_held<L: Layout>(
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
) -> u8 {
    if !t.can(Capability::Replicate) || c.replicates.is_zero() {
        return 0;
    }
    let StackItem::Spell { card, face, .. } = entry.item else {
        return 0;
    };
    let Some(CostPart::Chosen(
        _,
        Chosen {
            zone: Zone::Graveyard,
            measure: Measure::Count(each),
            ..
        },
    )) = chosen_part(t.def(card).face(face))
    else {
        return 0;
    };
    u8::try_from(c.replicates.to_u64().saturating_mul(u64::from(*each))).unwrap_or(u8::MAX)
}

/// The life and energy that paying `parts`, those of a squad cost, `times` times takes.
pub(in crate::casting) fn toll_of(parts: &[CostPart], times: u64) -> Toll {
    let mut toll = Toll::NONE;
    for part in parts {
        if let CostPart::Life(each) = *part {
            let life = u16::try_from(times.saturating_mul(u64::from(each))).unwrap_or(u16::MAX);
            toll = toll.and_life(life);
        } else if let CostPart::PayCounters(CounterKind::Energy, each) = *part {
            let energy = u16::try_from(times.saturating_mul(u64::from(each))).unwrap_or(u16::MAX);
            toll = toll.and(Toll { life: 0, energy });
        }
    }
    toll
}

/// The object payment of one spell's nonmana squad cost.
struct SquadPay<'a, L: Layout> {
    t: &'a GameTable,
    player: Seat,
    spell: L::Slot,
    face: &'a Face,
    costs: Castings,
    action: CostAction,
    chosen: &'static Chosen,
}

impl<'a, L: Layout> SquadPay<'a, L> {
    fn of(
        t: &'a GameTable,
        player: Seat,
        spell: L::Slot,
        face: &'a Face,
        costs: Castings,
        times: u64,
    ) -> Result<Option<(Self, u8)>, Full> {
        if times == 0 {
            return Ok(None);
        }
        let Some(CostPart::Chosen(action, chosen)) = chosen_part(face) else {
            return Ok(None);
        };
        let Measure::Count(each) = chosen.measure else {
            unreachable!("the card table refuses any other squad chosen measure");
        };
        let total = times
            .checked_mul(u64::from(each))
            .ok_or_else(Full::here)
            .and_then(step_count)?;
        if total == 0 {
            return Ok(None);
        }
        Ok(Some((
            Self {
                t,
                player,
                spell,
                face,
                costs,
                action: *action,
                chosen,
            },
            total,
        )))
    }

    #[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
    fn of_top(s: &State<L>, t: &'a GameTable, times: u64) -> Result<Option<(Self, u8)>, Full> {
        let Some(entry) = s.stack().last() else {
            return Ok(None);
        };
        let Some(spell) = entry.spell() else {
            return Ok(None);
        };
        let face = t.def(entry.card()).face(entry.face());
        Self::of(
            t,
            entry.controller(),
            spell.slot,
            face,
            entry.costs(),
            times,
        )
    }

    /// The objects that can still pay: never the spell itself, and never a permanent already
    /// tapped for another part of the cost (see CR 118.3).
    fn able(&self, s: &State<L>) -> Bitboard<L::Slot> {
        candidates(s, self.t, self.player, self.spell, self.action, self.chosen)
            & !super::super::reduced::tapped(s, self.t)
    }

    /// How many times the counters of the permanents that can pay cover a part that removes one
    /// ([`super::among`]), beside those that the spell's other parts remove from the same
    /// permanents: no more than there are, and no more than both supplies together leave once the
    /// others are paid (see CR 118.3). None for a part that removes no counters.
    fn counters(&self, s: &State<L>) -> Option<u64> {
        self.counters_of(s, self.able(s))
    }

    /// [`Self::counters`] of the permanents `own` alone.
    fn counters_of(&self, s: &State<L>, own: Bitboard<L::Slot>) -> Option<u64> {
        let kind = super::among::removes(self.action)?.kind;
        let mut most = super::among::total(s, self.t, own, kind);
        for part in splice::cost_parts(s, self.t, self.spell, self.face, self.costs) {
            if let CostPart::Chosen(action, chosen) = part
                && let Some(taken) = super::among::removes(*action)
                && let Measure::Count(n) = chosen.measure
            {
                let theirs = candidates(s, self.t, self.player, self.spell, *action, chosen);
                let total = |among, kind| super::among::total(s, self.t, among, kind);
                // The counters that both parts could take are counted once.
                let both = own & theirs;
                let shared = match (kind, taken.kind) {
                    (Some(one), Some(other)) if one != other => 0,
                    (one, other) => total(both, one.or(other)),
                };
                let supply = total(own, kind) + total(theirs, taken.kind) - shared;
                most = most.min(supply.saturating_sub(u64::from(n)));
            }
        }
        // A payment counts the counters left to remove in a `u8`.
        Some(most.min(u64::from(u8::MAX)))
    }

    /// Whether the spell has another part, which may compete for one of the same objects.
    fn shares(&self, s: &State<L>) -> bool {
        splice::cost_parts(s, self.t, self.spell, self.face, self.costs)
            .next()
            .is_some()
    }

    /// Whether `left` more objects can be picked beside `picked`, leaving the spell's other parts
    /// payable once all of them have paid. None of `failed` is picked, since every set with one of
    /// them was tried: the order of the picks changes nothing, so no set is tried twice.
    fn completes(
        &self,
        s: &State<L>,
        picked: Bitboard<L::Slot>,
        mut failed: Bitboard<L::Slot>,
        left: u8,
    ) -> Result<bool, Full> {
        if let Some(counters) = self.counters(s) {
            return Ok(counters >= u64::from(left));
        }
        let able = self.able(s) & !picked & !failed;
        if s.each_token(able).count() < u64::from(left) {
            return Ok(false);
        }
        if !self.shares(s) {
            return Ok(true);
        }
        if left == 0 {
            let mut paid = s.clone();
            crate::coverage::without_recording(|| {
                let mut sink = Sink::off();
                pay_with_all(
                    &mut paid,
                    self.t,
                    &mut sink,
                    self.action,
                    self.chosen,
                    self.player,
                    picked,
                )
            })?;
            return other_parts_payable(
                &paid,
                self.t,
                self.player,
                self.spell,
                self.face,
                self.costs,
            );
        }
        for &slot in s.in_game_order(self.t, collapse(s, able))?.as_slice() {
            if self.completes_with(s, picked, failed, left, slot)? {
                return Ok(true);
            }
            failed.insert(slot);
        }
        Ok(false)
    }

    fn completes_with(
        &self,
        s: &State<L>,
        mut picked: Bitboard<L::Slot>,
        failed: Bitboard<L::Slot>,
        left: u8,
        slot: L::Slot,
    ) -> Result<bool, Full> {
        let mut after = s.clone();
        let one =
            crate::coverage::without_recording(|| split_one(&mut after, &mut Sink::off(), slot))?;
        picked.insert(one);
        self.completes(&after, picked, failed, left - 1)
    }
}

/// The greatest number of times `entry`'s nonmana squad parts can be paid (see CR 702.157a and
/// CR 118.3), or `None` if `entry` has no such cost ([`parts_of`]).
#[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
#[cold]
#[inline(never)]
pub(in crate::casting) fn max_repetitions<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
) -> Result<Option<u64>, Full> {
    let StackItem::Spell {
        object,
        card,
        face,
        costs,
        ..
    } = entry.item
    else {
        return Ok(None);
    };
    let face = t.def(card).face(face);
    let Some(parts) = parts_of(face) else {
        return Ok(None);
    };
    let player = entry.controller();
    let mut limit: Option<u64> = None;
    let mut cap = |bound: u64| {
        limit = Some(limit.map_or(bound, |cur| cur.min(bound)));
    };
    for part in parts {
        if let CostPart::Chosen(action, ref chosen) = *part {
            let Measure::Count(each) = chosen.measure else {
                unreachable!("the card table refuses any other squad chosen measure");
            };
            let squad = SquadPay {
                t,
                player,
                spell: object.slot,
                face,
                costs,
                action,
                chosen,
            };
            if let Some(counters) = squad.counters(s) {
                cap(counters);
                continue;
            }
            let able = squad.able(s);
            let mut most = (s.each_token(able).count() / u64::from(each))
                .min(u64::from(u8::MAX) / u64::from(each));
            if most > 0
                && splice::cost_parts(s, t, object.slot, face, costs)
                    .next()
                    .is_some()
            {
                while most > 0 {
                    let total = u8::try_from(most * u64::from(each)).unwrap_or(u8::MAX);
                    if squad.completes(s, Bitboard::EMPTY, Bitboard::EMPTY, total)? {
                        break;
                    }
                    most -= 1;
                }
            }
            cap(most);
        } else if let CostPart::Life(each) = *part {
            let each = u64::from(each);
            if life::can_pay_total_to_cast(s, t, player, L::Life::from(1_u8)) {
                let other_life =
                    u64::from(super::super::owed::of_face(t, face, costs, entry.x.to_u64()).life);
                let life_now = u64::try_from(s.player(player).life().to_i64().max(0)).unwrap_or(0);
                cap(life_now.saturating_sub(other_life) / each);
            } else {
                cap(0);
            }
        } else if let CostPart::PayCounters(kind, each) = *part {
            let others: u64 = face
                .cost_parts(costs, t.keyed_grants())
                .filter_map(|other| {
                    if let CostPart::PayCounters(other_kind, n) = *other
                        && other_kind == kind
                    {
                        Some(u64::from(n))
                    } else {
                        None
                    }
                })
                .sum();
            let held = s.player_counters_of(player, kind).to_u64();
            cap(held.saturating_sub(others) / u64::from(each));
        }
    }
    Ok(limit)
}

/// The most counters that `player`, casting `face` of the card in `slot` with `costs`, could remove
/// to lower its cost ([`SquadPay::counters`]).
pub(in crate::casting) fn most_counters<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> u64 {
    counter_payment(t, player, slot, face, costs)
        .and_then(|squad| squad.counters(s))
        .unwrap_or(0)
}

/// [`most_counters`] on the permanents that no mana ability of their own could take one from, by
/// removing it or by moving the permanent. Mana from any source leaves these, unless another
/// permanent's mana ability takes a chosen one.
pub(in crate::casting) fn counters_mana_leaves<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> u64 {
    let spends = |slot| {
        super::super::reduced::moves_itself(s, t, slot)
            || s.abilities(t, slot).any(|(_, ability)| {
                ability.kind() == AbilityKind::Mana
                    && (ability.cost().removes().is_some()
                        || ability.cost().removes_counted().is_some()
                        || ability
                            .cost()
                            .parts()
                            .iter()
                            .any(CostPart::removes_counters_among))
            })
    };
    counter_payment(t, player, slot, face, costs)
        .and_then(|squad| squad.counters_of(s, squad.able(s).filter(|slot| !spends(slot))))
        .unwrap_or(0)
}

/// The payment of the counters that lower the cost of `face`, if it has any.
fn counter_payment<'a, L: Layout>(
    t: &'a GameTable,
    player: Seat,
    slot: L::Slot,
    face: &'a Face,
    costs: Castings,
) -> Option<SquadPay<'a, L>> {
    let Some(CostPart::Chosen(action, chosen)) = chosen_part(face) else {
        return None;
    };
    Some(SquadPay {
        t,
        player,
        spell: slot,
        face,
        costs,
        action: *action,
        chosen,
    })
}

/// Whether `player` can still pay `times` repetitions of `face`'s nonmana squad cost, beside
/// its other parts (see CR 601.2g–h).
#[cold]
#[inline(never)]
pub(in crate::casting) fn payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
    times: u64,
) -> Result<bool, Full> {
    if times == 0 || !t.can(Capability::Replicate) {
        return Ok(true);
    }
    let Some(parts) = parts_of(face) else {
        return Ok(true);
    };
    for part in parts {
        if let CostPart::Chosen(..) = *part {
            let Some((squad, total)) = SquadPay::of(t, player, slot, face, costs, times)? else {
                continue;
            };
            if !squad.completes(s, Bitboard::EMPTY, Bitboard::EMPTY, total)? {
                return Ok(false);
            }
        } else if let CostPart::Life(each) = *part {
            let other_life = u64::from(super::super::owed::of_face(t, face, costs, 0).life);
            let Some(total) = times
                .checked_mul(u64::from(each))
                .and_then(|n| n.checked_add(other_life))
                .and_then(|n| i64::try_from(n).ok())
                .and_then(L::Life::try_from_i64)
            else {
                return Ok(false);
            };
            if !life::can_pay_total_to_cast(s, t, player, total) {
                return Ok(false);
            }
        } else if let CostPart::PayCounters(kind, each) = *part {
            let others: u64 = face
                .cost_parts(costs, t.keyed_grants())
                .filter_map(|other| {
                    if let CostPart::PayCounters(other_kind, n) = *other
                        && other_kind == kind
                    {
                        Some(u64::from(n))
                    } else {
                        None
                    }
                })
                .sum();
            let need = times.saturating_mul(u64::from(each)).saturating_add(others);
            if s.player_counters_of(player, kind).to_u64() < need {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// Pays the nonmana squad parts of the spell on top of the stack once its mana (and escalate, if
/// any) are paid, then continues to the spell's other parts ([`pay`]).
#[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
#[cold]
#[inline(never)]
pub(in crate::casting) fn pay_spell<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: Casting<L>,
) -> Result<(), Full> {
    if !t.can(Capability::Replicate) || c.replicates.is_zero() {
        return pay(s, t, sink, c, 0);
    }
    let entry = super::top(s);
    let StackItem::Spell { card, face, .. } = entry.item else {
        return pay(s, t, sink, c, 0);
    };
    let face = t.def(card).face(face);
    let Some(parts) = parts_of(face) else {
        return pay(s, t, sink, c, 0);
    };
    let times = c.replicates.to_u64();
    let player = c.player;
    for part in parts {
        if let CostPart::Life(each) = *part {
            let total = times
                .checked_mul(u64::from(each))
                .and_then(|n| i64::try_from(n).ok())
                .and_then(L::Life::try_from_i64)
                .ok_or_else(Full::here)?;
            life::pay(&mut Game::new(s, t, sink), player, total)?;
        } else if let CostPart::PayCounters(kind, each) = *part {
            let total = times
                .checked_mul(u64::from(each))
                .and_then(L::Count::try_from_u64)
                .ok_or_else(Full::here)?;
            pay_player_counter_count(s, t, sink, player, kind, total)?;
        }
    }
    if let Some((squad, total)) = SquadPay::of_top(s, t, times)? {
        if super::among::removes(squad.action).is_some() {
            if super::among::pay_or_ask(s, t, sink, c, PART, total)? {
                return Ok(());
            }
            return pay(s, t, sink, c, 0);
        }
        ask_for_objects(s, c, PART, total);
        return Ok(());
    }
    pay(s, t, sink, c, 0)
}

/// Those of `able` that may be picked next for a nonmana squad cost and leave the spell's other
/// parts payable.
#[cold]
#[inline(never)]
pub(super) fn completable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    paying: &PayingObjects<L>,
    able: Bitboard<L::Slot>,
) -> Result<Bitboard<L::Slot>, Full> {
    let (squad, _) = SquadPay::of_top(s, t, c.replicates.to_u64())?
        .expect("a spell paying a nonmana squad cost");
    let able = able & squad.able(s);
    if !squad.shares(s) {
        return Ok(able);
    }
    let mut completable = Bitboard::EMPTY;
    for &slot in s.in_game_order(t, able)?.as_slice() {
        if squad.completes_with(s, paying.chosen, Bitboard::EMPTY, paying.left, slot)? {
            completable.insert(slot);
        }
    }
    Ok(completable)
}
