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
use crate::replacement::event::{Dealers, MatchedEvent, Recipient};
use crate::stack::trigger::match_kind;
use crate::stack::trigger::subject::MatchSubject;
use crate::state::{ObjectRef, State};
use crate::table::GameTable;

/// What one source dealt in all at one time, and to whom.
#[derive(Clone, Debug)]
pub(crate) struct SourceTotal<L: Layout> {
    source: ObjectRef<L>,
    parts: Vec<Part<L>>,
}

/// Some of the damage of one source, dealt to one recipient.
#[derive(Clone, Copy, Debug)]
struct Part<L: Layout> {
    to: Recipient<L>,
    amount: L::Count,
    /// Which tokens of a stack deal it, each a source of its own share.
    dealers: Dealers<L>,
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
            parts: Vec::new(),
        }
    }

    /// Adds the `amount` that the tokens `dealers` of it dealt to `to`, after prevention and
    /// replacement. Damage that was all prevented was not dealt.
    pub(crate) fn add(
        &mut self,
        to: Recipient<L>,
        amount: L::Count,
        dealers: Dealers<L>,
    ) -> Result<(), Full> {
        if amount.is_zero() {
            return Ok(());
        }
        // Two shares of it may reach one recipient, where an effect redirects one of them.
        if let Some(part) = self.parts.iter_mut().find(|part| part.to == to) {
            part.amount = part.amount.checked_add(amount).ok_or_else(Full::here)?;
            part.dealers = part.dealers.joined(dealers, part.amount.to_u64());
        } else {
            self.parts.push(Part {
                to,
                amount,
                dealers,
            });
        }
        Ok(())
    }

    /// The places in the stack where the tokens from there on dealt other damage than those before,
    /// in order. Tokens between two of them dealt the same.
    fn places(&self) -> Vec<u64> {
        let mut places: Vec<u64> = (self.parts.iter())
            .flat_map(|part| {
                let first = part.dealers.first();
                let end = first + part.dealers.tokens();
                [first, end - 1, end]
            })
            .collect();
        vellum_kernel::sorting::sort(&mut places);
        places.dedup();
        places
    }

    /// What the token at `place` in the stack dealt in all, for the triggers that count it, as the
    /// event of `tokens` tokens that each dealt the same. None for one whose damage was all prevented.
    fn of_token(
        &self,
        s: &State<L>,
        combat: bool,
        place: u64,
        tokens: u64,
    ) -> Result<Option<MatchedEvent<L>>, Full> {
        let (mut total, mut shares) = (0_u64, 0);
        let (mut hit_player, mut permanents) = (false, Bitboard::EMPTY);
        for part in &self.parts {
            let amount = part.amount.to_u64();
            let mut share = part.dealers.share(amount, place);
            if share == 0 {
                continue;
            }
            // What some permanent or player was dealt. One token may deal combat damage to several
            // tokens of a stack.
            let mut dealt = share;
            match part.to {
                Recipient::Permanent(object) => {
                    permanents.insert(object.slot);
                    let dealt_to = tokens_of(s, object);
                    if combat && dealt_to > part.dealers.tokens() {
                        dealt = amount / dealt_to;
                    }
                    // Noncombat damage to a stack is what each token was dealt, except where each
                    // token dealt it to itself alone.
                    let itself = object == self.source && part.dealers.tokens() == dealt_to;
                    if !combat && !itself {
                        share = share.saturating_mul(dealt_to);
                    }
                }
                Recipient::Player(_) => hit_player = true,
            }
            total = total.saturating_add(share);
            if (1..=u64::from(Trigger::MOST_EXACT_DAMAGE)).contains(&dealt) {
                shares |= 1 << dealt;
            }
        }
        if total == 0 {
            return Ok(None);
        }
        Ok(Some(MatchedEvent::DealtTotal {
            source: self.source,
            amount: L::Count::try_from_u64(total).ok_or_else(Full::here)?,
            combat,
            hit_player,
            permanents,
            shares,
            tokens,
        }))
    }
}

/// What each source dealt in all in a combat damage step.
pub(crate) type SourceTotals<L> = Vec<SourceTotal<L>>;

/// Adds the combat damage `source` dealt to one recipient, and which tokens of its stack did, to its
/// total for the step.
#[cold]
#[inline(never)]
pub(crate) fn add_source_dealt<L: Layout>(
    sources: &mut SourceTotals<L>,
    source: ObjectRef<L>,
    to: Recipient<L>,
    (amount, dealers): (L::Count, Dealers<L>),
) -> Result<(), Full> {
    if amount.is_zero() {
        return Ok(());
    }
    if let Some(total) = sources.iter_mut().find(|total| total.source == source) {
        return total.add(to, amount, dealers);
    }
    let mut total = SourceTotal::new(source);
    total.add(to, amount, dealers)?;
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
/// ([`Exact::DamageToAny`]), once all of it is dealt (see CR 510.2). Each token of a stack is a source
/// of its own share, so tokens that dealt different amounts are offered apart. Damage that was
/// all prevented was not dealt (see CR 603.2g).
#[cold]
#[inline(never)]
pub(crate) fn match_dealt_total<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    total: &SourceTotal<L>,
    combat: bool,
) -> Result<(), Full> {
    let places = total.places();
    for (&place, &next) in places.iter().zip(places.iter().skip(1)) {
        let Some(dealt) = total.of_token(s, combat, place, next - place)? else {
            continue;
        };
        match_kind(s, t, &dealt)?;
        // "Until your next turn, whenever either of those creatures deals combat damage".
        offer_delayed(s, t, &dealt, &|_| true)?;
    }
    Ok(())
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
