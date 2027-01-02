//! Which of the damage dealt at one time an effect of a limited amount applies to: a shield that
//! prevents the next N damage ([`vellum_kernel::state::ShieldLimit::Next`], see [CR 615.7]), or a
//! redirection of the next N damage ([`vellum_card::Rewrite::RedirectNext`]).
//!
//! The rule says of such a shield (see CR 615.7): "If damage would be dealt to the shielded permanent or player by
//! two or more applicable sources at the same time, the player or the controller of the permanent
//! chooses which damage the shield prevents." The same is true of one source that would deal damage
//! to several things that one effect protects, and of a redirection (Harm's Way's ruling: "You
//! choose which 2 damage is redirected.").
//!
//! The damage of one time is replaced one source and recipient at a time. So before any of it is,
//! [`Prevented::share_limited`] has the player say how much of each part the effect applies to,
//! where it can't apply to all of them. Each part then leaves the others what they were given. A
//! shield for the next time that any of several sources would deal damage is given one of them
//! ([`next_time`]).
//!
//! Implements: none. The kernel's prevention module declares CR 615.7.
//!
//! [CR 615.7]: https://yawgatog.com/resources/magic-rules/#R6157

use vellum_card::DamageSharePart;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::{Candidate, Change, Damage, Key, Preventable, Prevented, affected, candidates};
use crate::bitboard::Bitboard;
use crate::card::Prompt;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::{Dealers, Recipient};
use crate::state::{ObjectRef, State};

mod next_time;
pub(super) use next_time::Awaited;

/// What a source is about to deal to a recipient: the damage of each of its tokens, and how many
/// tokens it stands for.
pub(crate) type Dealing<L> = (ObjectRef<L>, Recipient<L>, <L as Layout>::Count, u64);

/// How much of a limited effect is kept for the damage of `source` to `to`.
pub(super) struct Kept<L: Layout> {
    by: Key<L::Slot>,
    /// The permanent the shield is on, if any, so two shields duplicated from a split token stack
    /// (which share a timestamp) stay distinct.
    on: Option<L::Slot>,
    source: ObjectRef<L>,
    to: Recipient<L>,
    amount: u64,
}

/// A limited shield or redirection found in [`Prevented::share`], with its owning permanent (if
/// any) and remaining amount.
type Limited<S> = (Candidate<S>, Option<S>, u64);

/// The damage that one source would deal to one recipient.
struct Part<L: Layout> {
    damage: Damage<L>,
    /// How much of it no effect was given yet.
    amount: u64,
    found: Vec<Candidate<L::Slot>>,
    /// The shields for the next time that apply to it, unless something prevents all of it anyway.
    next_times: Vec<Candidate<L::Slot>>,
}

impl<L: Layout> Prevented<L> {
    /// Asks how each effect of a limited amount is shared out among the damage `dealt` at one time,
    /// which may be `combat` damage and `preventable`. Nothing is asked where the effect applies to
    /// all of the damage it could, or to one part of it alone. One AND while no resolved effect
    /// prevents or changes damage.
    #[inline]
    pub(crate) fn share_limited(
        &mut self,
        game: &mut Game<'_, L>,
        (combat, preventable): (bool, Preventable),
        dealt: &mut dyn Iterator<Item = Dealing<L>>,
    ) -> Result<(), Full> {
        if game.state().has_damage_effects() && game.sink.asking.is_open() {
            self.share(game, (combat, preventable), dealt)?;
        }
        Ok(())
    }

    #[cold]
    #[inline(never)]
    fn share(
        &mut self,
        game: &mut Game<'_, L>,
        (combat, preventable): (bool, Preventable),
        dealt: &mut dyn Iterator<Item = Dealing<L>>,
    ) -> Result<(), Full> {
        let (s, t) = (game.state(), game.table());
        let mut parts: Vec<Part<L>> = Vec::new();
        for (source, to, each, tokens) in dealt {
            let mut amount = each.to_u64().saturating_mul(tokens);
            if let Recipient::Permanent(on) = to
                && !combat
                && s.permanent(on).is_some()
                && s.shares_a_shield(s.controller(on.slot), source, preventable.of(s, t, to))
            {
                // Each token of a stack is dealt its own damage ("shared_shield").
                amount = amount.saturating_mul(s.multiplicity(on.slot));
            }
            if amount == 0 {
                continue;
            }
            let same = |part: &&mut Part<L>| part.damage.source == source && part.damage.to == to;
            if let Some(part) = parts.iter_mut().find(same) {
                part.amount = part.amount.saturating_add(amount);
                continue;
            }
            let damage = Damage {
                source,
                to,
                amount: each,
                dealers: Dealers::ONE,
                combat,
                preventable,
                shielded: false,
            };
            parts.push(Part {
                damage,
                amount,
                found: Vec::new(),
                next_times: Vec::new(),
            });
        }
        if parts.len() < 2 {
            return Ok(());
        }
        let mut limited: Vec<Limited<L::Slot>> = Vec::new();
        for part in &mut parts {
            let all = candidates(s, t, &part.damage, self, &[])?;
            let all = || all.as_slice().iter().flatten();
            if all().all(|c| c.change != Change::PreventAll) {
                part.next_times
                    .extend(all().filter(|c| next_time::is_one(s, c)));
            }
            for &found in all() {
                let Some(left) = left_of(s, &found) else {
                    continue;
                };
                let on = s.shield_on(found.at);
                part.found.push(found);
                if (limited.iter())
                    .all(|&(other, other_on, _)| (other.key, other_on) != (found.key, on))
                {
                    limited.push((found, on, left));
                }
            }
        }
        // The affected players choose in turn order (see CR 101.4), each for their permanents before
        // themselves. The last part is given what is left, so a player is seldom asked about.
        let order: Vec<Seat> = s.players_in_turn_order(s.players()).collect();
        vellum_kernel::sorting::by_key(&mut parts, |part| {
            let player = affected(s, part.damage.to);
            let place = order.iter().position(|&other| other == player);
            let is_player = matches!(part.damage.to, Recipient::Player(_));
            (place.unwrap_or(order.len()), is_player)
        });
        self.choose_next_times(game, &mut parts)?;
        for (by, on, left) in limited {
            let s = game.state();
            let mut hit: Vec<&mut Part<L>> = (parts.iter_mut())
                .filter(|part| {
                    part.amount > 0
                        && part
                            .found
                            .iter()
                            .any(|c| (c.key, s.shield_on(c.at)) == (by.key, on))
                })
                .collect();
            let all = hit
                .iter()
                .fold(0, |n: u64, part| n.saturating_add(part.amount));
            let shares = if hit.len() > 1 && all > left {
                let of: Vec<_> = hit.iter().map(|part| (part.damage, part.amount)).collect();
                let shares = by_source(game, by.change, left, &of)?;
                for (part, &amount) in hit.iter().zip(&shares) {
                    self.kept.push(Kept {
                        by: by.key,
                        on,
                        source: part.damage.source,
                        to: part.damage.to,
                        amount,
                    });
                }
                shares
            } else {
                hit.iter().map(|part| part.amount.min(left)).collect()
            };
            // Another effect has only the rest to apply to.
            for (part, share) in hit.iter_mut().zip(shares) {
                part.amount -= share;
            }
        }
        Ok(())
    }

    /// Notes that the damage of `source` to `to` is being replaced now, so nothing is kept for it any
    /// more: it takes what the other parts leave.
    #[inline]
    pub(crate) fn takes_its_share(&mut self, source: ObjectRef<L>, to: Recipient<L>) {
        if !self.kept.is_empty() {
            self.kept
                .retain(|kept| kept.source != source || kept.to != to);
        }
        if !self.awaited.is_empty() {
            self.meets_its_shields(source, to);
        }
    }

    /// How much of `amount` the effect `by`, at `at` in the store, may apply to: all of it, unless some
    /// of the effect is kept for other damage dealt at the same time.
    pub(super) fn not_kept(
        &self,
        s: &State<L>,
        (by, at): (Key<L::Slot>, usize),
        amount: L::Count,
    ) -> L::Count {
        let on = s.shield_on(at);
        let kept = (self.kept.iter())
            .filter(|kept| kept.by == by && kept.on == on)
            .fold(0, |n: u64, kept| n.saturating_add(kept.amount));
        if kept == 0 {
            return amount;
        }
        let Some(left) = s.left_of_next_damage(at) else {
            return amount;
        };
        let most = left.to_u64().saturating_sub(kept);
        // A number no larger than one that `L` counts is one that it counts too.
        L::Count::try_from_u64(most.min(amount.to_u64())).unwrap_or(amount)
    }
}

/// How much is left of an effect of a limited amount, or none for any other.
fn left_of<L: Layout>(s: &State<L>, c: &Candidate<L::Slot>) -> Option<u64> {
    matches!(
        c.change,
        Change::PreventSome | Change::PreventLinked | Change::RedirectNext
    )
    .then(|| s.left_of_next_damage(c.at))
    .flatten()
    .map(vellum_kernel::UnsignedNumber::to_u64)
}

/// Shares out `left` of an effect that makes `change` among the damage `of`, more than `left` in all:
/// first among the sources, where there are several, and then among what each of them damages.
fn by_source<L: Layout>(
    game: &mut Game<'_, L>,
    change: Change,
    left: u64,
    of: &[(Damage<L>, u64)],
) -> Result<Vec<u64>, Full> {
    let mut sources: Vec<(usize, u64)> = Vec::new();
    for (at, (damage, amount)) in of.iter().enumerate() {
        match (sources.iter_mut()).find(|(first, _)| of[*first].0.source == damage.source) {
            Some((_, all)) => *all = all.saturating_add(*amount),
            None => sources.push((at, *amount)),
        }
    }
    let amounts: Vec<u64> = sources.iter().map(|&(_, all)| all).collect();
    let of_sources = share_out(left, &amounts, &mut |at, shares| {
        let (first, all) = sources[at];
        ask(game, change, &of[first].0, (true, all), shares)
    })?;
    let mut shares = vec![0; of.len()];
    for (&(first, _), of_source) in sources.iter().zip(of_sources) {
        let places: Vec<usize> = (first..of.len())
            .filter(|&at| of[at].0.source == of[first].0.source)
            .collect();
        let amounts: Vec<u64> = places.iter().map(|&at| of[at].1).collect();
        let to_each = share_out(of_source, &amounts, &mut |at, shares| {
            let (damage, amount) = &of[places[at]];
            ask(game, change, damage, (false, *amount), shares)
        })?;
        for (at, share) in places.into_iter().zip(to_each) {
            shares[at] = share;
        }
    }
    Ok(shares)
}

/// Asks for one share, the least and the most it may be.
type AskShare<'a> = dyn FnMut(usize, (u64, u64)) -> Result<u64, Full> + 'a;

/// Shares out `left` among parts of these `amounts`, none more than its amount and all of it if they
/// come to as much. `asked` says each share that is not settled by the others.
fn share_out(mut left: u64, amounts: &[u64], asked: &mut AskShare<'_>) -> Result<Vec<u64>, Full> {
    let mut shares = Vec::with_capacity(amounts.len());
    for (at, &amount) in amounts.iter().enumerate() {
        let others = (amounts[at + 1..].iter()).fold(0, |n: u64, &other| n.saturating_add(other));
        let most = amount.min(left);
        let least = left.saturating_sub(others).min(most);
        let share = if least == most {
            most
        } else {
            asked(at, (least, most))?
        };
        left -= share;
        shares.push(share);
    }
    Ok(shares)
}

/// Asks the player who is dealt `damage`, or who controls what is, how much of `amount` damage an
/// effect that makes `change` applies to: of that from its source, or else of that to its recipient.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the prompt only says the amount, which is at most the largest number it can"
)]
fn ask<L: Layout>(
    game: &mut Game<'_, L>,
    change: Change,
    damage: &Damage<L>,
    (from_source, amount): (bool, u64),
    (least, most): (u64, u64),
) -> Result<u64, Full> {
    let s = game.state();
    let (part, about) = match damage.to {
        _ if from_source => (DamageSharePart::From, Some(damage.source)),
        Recipient::Permanent(on) => (DamageSharePart::To, Some(on)),
        Recipient::Player(player) => (DamageSharePart::ToPlayer(player), None),
    };
    let about = (about.filter(|&object| s.is_current(object)))
        .map_or(Bitboard::EMPTY, |object| Bitboard::single(object.slot));
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    for n in least..=most {
        options.push(Opt::Number(
            L::Count::try_from_u64(n).ok_or_else(Full::here)?,
        ))?;
    }
    let redirects = change == Change::RedirectNext;
    let prompt = Prompt::damage_share(part, redirects, amount.min(u16::MAX.into()) as u16);
    let player = affected(s, damage.to);
    let question = Decision::options(player, DecisionKind::Mode, options, prompt).about(about);
    let answer = crate::replacement::answer(game.state, game.sink, &question)?;
    let Some(Opt::Number(share)) = question.candidates.option(answer) else {
        unreachable!("a share is answered with one of its numbers")
    };
    Ok(share.to_u64())
}
