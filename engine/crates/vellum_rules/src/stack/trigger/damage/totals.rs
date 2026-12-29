//! What one source deals in all at one time, to every recipient, for the triggers that count it: "deals
//! N or more damage", "deals damage to one or more creatures" and "if at least one permanent or
//! player was dealt exactly 2 of that damage".
//!
//! Implements: none. Matches damage triggers under the rules the trigger module declares.

use vellum_card::{DealtTo, Exact, Trigger};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::{counts, damaged_permanent, offer_delayed};
use crate::bitboard::Bitboard;
use crate::card::{TriggerEvent, Words};
use crate::combat::damage::tokens_of;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::{MatchedEvent, Recipient};
use crate::stack::trigger::match_kind;
use crate::stack::trigger::subject::MatchSubject;
use crate::state::{ObjectRef, State};
use crate::table::GameTable;

/// What one source dealt in all at one time, and to whom.
#[derive(Clone, Debug)]
pub(crate) struct SourceTotal<L: Layout> {
    source: ObjectRef<L>,
    amount: L::Count,
    /// How many tokens of a stack deal it, each a source of an equal share, or 1 for any other
    /// source and for one token of a stack. Combat damage is dealt by the whole stack.
    tokens: u64,
    /// Each permanent and player dealt some of it, once, with how much.
    parts: Vec<(Recipient<L>, L::Count)>,
}

/// The damage of a [`MatchedEvent::DealtTotal`], for the triggers on it ([`total_counts`]).
#[derive(Clone, Copy)]
pub(in crate::stack::trigger) struct Total<L: Layout> {
    pub(in crate::stack::trigger) source: ObjectRef<L>,
    pub(in crate::stack::trigger) amount: L::Count,
    pub(in crate::stack::trigger) permanents: Bitboard<L::Slot>,
    pub(in crate::stack::trigger) shares: u64,
}

impl<L: Layout> SourceTotal<L> {
    /// The total of `source` before it has dealt any damage.
    pub(crate) fn new(source: ObjectRef<L>) -> Self {
        SourceTotal {
            source,
            amount: L::Count::ZERO,
            tokens: 1,
            parts: Vec::new(),
        }
    }

    /// [`SourceTotal::new`] of the damage that `tokens` tokens of the stack `source` deal together.
    pub(crate) fn of_tokens(source: ObjectRef<L>, tokens: u64) -> Self {
        SourceTotal {
            tokens: tokens.max(1),
            ..SourceTotal::new(source)
        }
    }

    /// Adds the `amount` it dealt to `to`, after prevention and replacement. Damage that was all
    /// prevented was not dealt.
    pub(crate) fn add(&mut self, to: Recipient<L>, amount: L::Count) -> Result<(), Full> {
        if amount.is_zero() {
            return Ok(());
        }
        self.amount = self.amount.checked_add(amount).ok_or_else(Full::here)?;
        // Two shares of it may reach one recipient, where an effect redirects one of them.
        if let Some((_, part)) = self.parts.iter_mut().find(|(had, _)| *had == to) {
            *part = part.checked_add(amount).ok_or_else(Full::here)?;
        } else {
            self.parts.push((to, amount));
        }
        Ok(())
    }

    /// The numbers from 1 to 63 that are exactly what some permanent or player was dealt, each as
    /// its bit ([`Trigger::MOST_EXACT_DAMAGE`]). Of a stack of tokens, what each token dealt, or
    /// for `combat` damage was dealt; `tokens` of them deal it.
    fn shares(&self, s: &State<L>, combat: bool, tokens: u64) -> u64 {
        self.parts.iter().fold(0, |shares, &(to, amount)| {
            let sharing = match to {
                Recipient::Permanent(object) if combat => tokens.max(tokens_of(s, object)),
                Recipient::Permanent(_) | Recipient::Player(_) => tokens,
            };
            let each = amount.to_u64() / sharing;
            if (1..=u64::from(Trigger::MOST_EXACT_DAMAGE)).contains(&each) {
                shares | 1 << each
            } else {
                shares
            }
        })
    }
}

/// What each source dealt in all in a combat damage step.
pub(crate) type SourceTotals<L> = Vec<SourceTotal<L>>;

/// Adds the combat damage `source` dealt to one recipient to its total for the step.
#[cold]
#[inline(never)]
pub(crate) fn add_source_dealt<L: Layout>(
    sources: &mut SourceTotals<L>,
    source: ObjectRef<L>,
    to: Recipient<L>,
    amount: L::Count,
) -> Result<(), Full> {
    if amount.is_zero() {
        return Ok(());
    }
    if let Some(total) = sources.iter_mut().find(|total| total.source == source) {
        return total.add(to, amount);
    }
    let mut total = SourceTotal::new(source);
    total.add(to, amount)?;
    sources.push(total);
    Ok(())
}

/// Offers what each source dealt in all in a combat damage step ([`match_dealt_total`]).
#[cold]
#[inline(never)]
pub(crate) fn match_dealt_totals<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sources: &SourceTotals<L>,
) -> Result<(), Full> {
    for total in sources {
        match_dealt_total(s, t, total, true)?;
    }
    Ok(())
}

/// Offers the damage of `total`, dealt at one time to every recipient, to the triggers on "deals N
/// or more damage" and on "deals damage to one or more creatures" ([`TriggerEvent::DealsDamage`]
/// with `at_least`), and on some permanent or player being dealt exactly N of it
/// ([`Exact::DamageToAny`]), once all of it is dealt (see CR 510.2). Each token of a stack is a source of its own share. Damage that was all
/// prevented was not dealt (see CR 603.2g).
#[cold]
#[inline(never)]
pub(crate) fn match_dealt_total<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    total: &SourceTotal<L>,
    combat: bool,
) -> Result<(), Full> {
    let source = total.source;
    let tokens = if combat {
        tokens_of(s, source)
    } else {
        total.tokens
    };
    let amount = if tokens > 1 {
        L::Count::try_from_u64(total.amount.to_u64() / tokens).ok_or_else(Full::here)?
    } else {
        total.amount
    };
    if amount.is_zero() {
        return Ok(());
    }
    let (mut hit_player, mut permanents) = (false, Bitboard::EMPTY);
    for &(to, _) in &total.parts {
        match to {
            Recipient::Permanent(object) => permanents.insert(object.slot),
            Recipient::Player(_) => hit_player = true,
        }
    }
    let dealt = MatchedEvent::DealtTotal {
        source,
        amount,
        combat,
        hit_player,
        permanents,
        shares: total.shares(s, combat, tokens),
        tokens,
    };
    match_kind(s, t, &dealt)?;
    // "Until your next turn, whenever either of those creatures deals combat damage".
    offer_delayed(s, t, &dealt, &|_| true)
}

/// Whether the damage of `total` counts for `event`, a trigger on what its source deals in all: when
/// it is enough damage of the right kind from the right source, and for damage to "one or more"
/// permanents ([`vellum_card::Trigger::deals_damage_to_one_or_more`]) when the trigger's filter
/// accepts one of those dealt some. For "at least one permanent or player was dealt exactly 2 of
/// that damage" it is any of them ([`Exact::DamageToAny`]). Each is read after all the damage is dealt
/// (see [CR 603.10]): "Normally, objects that exist immediately after an event are checked to see if
/// the event matched any trigger conditions". One dealt lethal damage is still on the battlefield
/// then, as state-based actions are checked only later (see CR 704.3).
///
/// [CR 603.10]: https://yawgatog.com/resources/magic-rules/#R60310
pub(in crate::stack::trigger) fn total_counts<L: Layout>(
    subject: &MatchSubject<'_, L>,
    event: TriggerEvent,
    total: Total<L>,
    combat: bool,
    words: impl Fn() -> Words,
) -> bool {
    if let TriggerEvent::Exactly(Exact::DamageToAny(n)) = event {
        return total.shares & (1 << n) != 0 && subject.matches_source(total.source, &words);
    }
    let TriggerEvent::DealsDamage {
        dealing,
        to,
        at_least: Some(least),
        ..
    } = event
    else {
        return false;
    };
    if !counts(dealing, combat)
        || total.amount.to_u64() < u64::from(least)
        || !subject.matches_source(total.source, &words)
    {
        return false;
    }
    let DealtTo::Permanent(filter) = to else {
        return true;
    };
    total.permanents.any(|slot| {
        damaged_permanent(subject, filter, subject.state.object_ref(slot), &words).is_some()
    })
}
