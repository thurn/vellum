//! The rollout policy's answer to how many of a player's counters to pay
//! ([`Purpose::PayAnyCounters`]) when the next instruction uses the payment as a mana-value
//! threshold.
//!
//! The default answer, the first option, would pay 0 and still destroy every permanent of
//! mana value 0, and paying everything would destroy the deciding player's own board too. So
//! the policy reads the filter that compares mana value with the amount paid and scores each
//! amount by what it takes from the opponent less what it takes from the decider. The options
//! are listed from 0 up and the first of equal scores wins, so the policy pays the least
//! that reaches the best score, keeping the rest of the counters.
//!
//! It also answers which kind of counter to remove next ([`Purpose::RemoveCounterKind`]),
//! where the first option would remove an opponent's -1/-1 counters as readily as their +1/+1
//! counters. It reads only the counters on the permanent or player, which every player sees.
//!
//! [`Purpose::PayAnyCounters`]: vellum_engine::card::Purpose::PayAnyCounters
//! [`Purpose::RemoveCounterKind`]: vellum_engine::card::Purpose::RemoveCounterKind

use crate::bounded::Quantity as _;
use vellum_engine::card::{Ability, Amount, Node, Purpose, Words};
use vellum_engine::filter::{Evaluate as _, Filter};
use vellum_engine::state::{CounterKind, Zone, ZoneKey};
use vellum_engine::{Choice, Decision, GameTable, Layout, Observation, Opt, UnsignedNumber as _};

use super::policy::Policy;
use super::{Pick, RolloutPolicy};

impl RolloutPolicy {
    /// Chooses the payment during inline resolution, where the interpreter supplies the
    /// ability directly because it has already removed the stack entry.
    pub(super) fn inline_counter_payment<L: Layout>(
        &self,
        t: &GameTable,
        obs: Observation<'_, L>,
        d: &Decision<L>,
        ability: &'static Ability,
    ) -> Choice {
        debug_assert_eq!(d.prompt.purpose, Purpose::PayAnyCounters);
        let policy = self.view(t, obs, d.player, false);
        let chosen = policy.pay_any_counters(d, Some(ability), &mut Pick::Best);
        if d.decider == d.player || d.len() == 1 {
            chosen
        } else {
            // As in `RolloutPolicy::worst`, a controller takes the first answer other than
            // the one the policy marked as best.
            Choice(u16::from(chosen == Choice(0)))
        }
    }
}

/// How a counter of a kind serves the permanent it is on: +1/+1, loyalty, shield, hone and
/// keyword counters help it (a hone counter through the creature its Equipment is attached to), -1/-1, stun and finality counters hurt it, and the rest do neither.
fn worth(kind: CounterKind) -> i32 {
    match kind {
        CounterKind::PlusOne | CounterKind::Loyalty | CounterKind::Shield | CounterKind::Hone => 1,
        CounterKind::MinusOne | CounterKind::Stun | CounterKind::Finality => -1,
        kind if kind.is_keyword() => 1,
        _ => 0,
    }
}

/// How a counter of a kind serves the player who has it: poison and rad counters hurt them, and
/// energy, experience and any other help them.
fn worth_to_player(kind: CounterKind) -> i32 {
    match kind {
        CounterKind::Poison | CounterKind::Rad => -1,
        _ => 1,
    }
}

impl<L: Layout> Policy<'_, L> {
    /// The answer to a [`Purpose::RemoveCounterKind`] choice: from an opponent's permanent,
    /// the counters that help it first, then the ones that do neither; from one of the decider's
    /// team, the counters that hurt it first, then the ones that do neither. Done, where the removal
    /// may stop, once only counters the decider would rather leave are left. Equal kinds take
    /// the first in [`CounterKind::ALL`] order, as the options are listed. A player's counters are
    /// weighed the same way ([`worth_to_player`]), so an opponent keeps their poison. A counter that
    /// goes onto another permanent rids nobody of it, so a move of "one or more" counters stops
    /// after the one it has to make.
    ///
    /// [`Purpose::RemoveCounterKind`]: vellum_engine::card::Purpose::RemoveCounterKind
    pub(super) fn remove_counter_kind(&self, d: &Decision<L>, pick: &mut Pick<'_, '_>) -> Choice {
        let player = d.prompt.counters_of_player();
        let mine = match player {
            Some(player) => self.friends.contains(player),
            None => (d.about.one_per_stack().sole()).is_some_and(|slot| self.ours(slot)),
        };
        let worth = if player.is_some() {
            worth_to_player
        } else {
            worth
        };
        let sign = if mine { -1 } else { 1 };
        pick.choose_fixed(d, |c| match c.option() {
            Some(Opt::Number(n)) => {
                let kind = CounterKind::ALL.get(usize::from(n.to_u8_saturating()))?;
                // Helping and hurting counters score 4 and 0 by whose they are, the rest 2.
                Some(2 + 2 * sign * worth(*kind))
            }
            // Between a kind to keep and one that does neither.
            Some(Opt::Done) => Some(if d.prompt.moves_counter() { 5 } else { 1 }),
            _ => None,
        })
    }

    /// The answer to a pick of permanents that lose all their counters, which the card rewards
    /// ([`vellum_engine::card::Prompt::remove_all_counters_each`]): each of the decider's own,
    /// each of an opponent's but one whose counters on the whole hurt it, and each of a teammate's
    /// whose counters don't help it.
    pub(super) fn remove_all_counters_each(
        &self,
        d: &Decision<L>,
        pick: &mut Pick<'_, '_>,
    ) -> Choice {
        let s = self.obs.shown();
        pick.choose_fixed(d, |c| match c.option() {
            Some(Opt::Done) => Some(0),
            Some(Opt::Object(slot)) => {
                let helped: i32 = s.counters(slot).iter().map(|(kind, _)| worth(kind)).sum();
                let holder = self.obs.controller(slot);
                let take = holder == self.me
                    || if self.friends.contains(holder) {
                        helped <= 0
                    } else {
                        helped >= 0
                    };
                take.then_some(1)
            }
            _ => None,
        })
    }

    /// The answer to a [`Purpose::PayAnyLife`] choice: enough to fill a hand of seven, keeping
    /// 10 life and drawing no more than the library holds.
    ///
    /// [`Purpose::PayAnyLife`]: vellum_engine::card::Purpose::PayAnyLife
    pub(super) fn pay_any_life(&self, d: &Decision<L>, pick: &mut Pick<'_, '_>) -> Choice {
        let life = self.obs.player(self.me).life().quantity();
        // The question of a permanent entering names it, and the life buys the size of the tokens it
        // makes: half of the life, which is never all of it. Anything else draws or finds cards.
        if !d.about.is_empty() {
            return pay_life_near(d, life / 2, pick);
        }
        let hand = self.obs.zone(ZoneKey::Of(self.me, Zone::Hand));
        let hand = self.obs.shown().unstacked(hand).count();
        let held = i32::try_from(hand).unwrap_or(i32::MAX);
        let library = i32::try_from(self.obs.library(self.me).len()).unwrap_or(i32::MAX);
        let most = (life - 10)
            .min(7_i32.saturating_sub(held))
            .min(library)
            .max(0);
        pay_life_near(d, most, pick)
    }

    /// The answer to a [`Purpose::BidLife`] choice: the least bid that tops the high one, while
    /// that is no more than a third of the decider's life, and otherwise a pass.
    ///
    /// [`Purpose::BidLife`]: vellum_engine::card::Purpose::BidLife
    pub(super) fn bid_life(&self, d: &Decision<L>, pick: &mut Pick<'_, '_>) -> Choice {
        let most = self.obs.player(self.me).life().quantity() / 3;
        let least = i32::from(d.prompt.count);
        let bid = if least <= most { least } else { 0 };
        pick.fixed(d, Choice::Number(u64::try_from(bid).unwrap_or(0)))
    }

    /// The answer to a [`Purpose::PutCounters`] choice: the most counters that do not hurt a
    /// permanent of the decider's team, or that hurt an opponent's, and none otherwise. The first option
    /// would put none, and a Saga copy that lasts one turn would do nothing but its first
    /// chapter.
    ///
    /// [`Purpose::PutCounters`]: vellum_engine::card::Purpose::PutCounters
    pub(super) fn put_counters(&self, d: &Decision<L>, pick: &mut Pick<'_, '_>) -> Choice {
        let mine = (d.about.one_per_stack().sole()).is_some_and(|slot| self.ours(slot));
        let hurts = d.prompt.counter_kind().is_some_and(|kind| worth(kind) < 0);
        let sign = if mine == hurts { -1 } else { 1 };
        pick.choose_fixed(d, |c| match c.option() {
            Some(Opt::Number(n)) => Some(sign * n.quantity()),
            _ => None,
        })
    }

    /// The answer to a [`Purpose::PayAnyCounters`] choice: the least amount with the best
    /// score ([`Policy::counter_payment_score`]).
    ///
    /// [`Purpose::PayAnyCounters`]: vellum_engine::card::Purpose::PayAnyCounters
    pub(super) fn pay_any_counters(
        &self,
        d: &Decision<L>,
        ability: Option<&'static Ability>,
        pick: &mut Pick<'_, '_>,
    ) -> Choice {
        let stakes = self.counter_payment_stakes(ability);
        pick.choose_fixed(d, |c| match c.option() {
            Some(Opt::Number(n)) => Some(Self::counter_payment_score(&stakes, n)),
            _ => None,
        })
    }

    /// For each permanent the resolving instruction after the payment would act on whatever
    /// was paid, its mana value and its worth: positive for the opponent's, negative for the
    /// deciding player's team. Empty when the resolving spell or ability reads the amount paid
    /// through no mana-value filter, so that paying more scores nothing.
    #[cold]
    #[inline(never)]
    fn counter_payment_stakes(&self, ability: Option<&'static Ability>) -> Vec<(u64, i64)> {
        let Some(filter) = ability.and_then(Self::paid_amount_filter) else {
            return Vec::new();
        };
        let s = self.obs.shown();
        // As in `Policy::sweep`, the filter is read as printed, and the mana-value part of it
        // passes every permanent here: each one's own mana value is compared with each amount.
        let printed = &Words::NONE;
        self.obs
            .battlefield()
            .iter()
            .filter(|&&slot| filter.matches_x(s, self.t, slot, self.me, printed, u32::MAX))
            .map(|&slot| {
                let v = i64::from(self.value(slot));
                let mult = i64::try_from(s.multiplicity(slot)).unwrap_or(i64::MAX);
                let weighted = v.saturating_mul(mult);
                let signed = if self.ours(slot) { -weighted } else { weighted };
                (s.mana_value(self.t, slot), signed)
            })
            .collect()
    }

    /// The score of paying `n`: the worth of the permanents in `stakes` with mana value `n` or
    /// less, the opponent's counting for and the team's against.
    fn counter_payment_score(stakes: &[(u64, i64)], n: L::Count) -> i32 {
        let n = u64::try_from(n.quantity()).unwrap_or(0);
        let total = stakes
            .iter()
            .filter(|&&(mana_value, _)| mana_value <= n)
            .map(|&(_, v)| v)
            .fold(0i64, i64::saturating_add);
        i32::try_from(total.clamp(i64::from(i32::MIN), i64::from(i32::MAX))).unwrap_or(0)
    }

    /// The resolving spell or ability's filter that compares mana value with the amount just
    /// paid ([`Amount::ThatMany`]). The walk sees the whole filter, including its card types,
    /// before the parts inside it.
    fn paid_amount_filter(ability: &Ability) -> Option<Filter> {
        let mut found: Option<Filter> = None;
        ability.walk(&mut |node| {
            if found.is_none()
                && let Node::Filter(filter) = node
                && matches!(filter.reads_amount(), Some(Amount::ThatMany))
            {
                found = Some(*filter);
            }
        });
        found
    }
}

/// The offered amount nearest to `desired`, or `desired` itself of a range that lists none.
fn pay_life_near<L: Layout>(d: &Decision<L>, desired: i32, pick: &mut Pick<'_, '_>) -> Choice {
    if let vellum_engine::Candidates::NumberRange(max) = d.candidates {
        let paid = i64::from(desired).clamp(0, max.quantity_i64());
        return pick.fixed(d, Choice::Number(paid.unsigned_abs()));
    }
    pick.choose_fixed(d, |c| match c.option() {
        Some(Opt::Number(n)) => Some(-(n.quantity() - desired).abs()),
        _ => None,
    })
}
