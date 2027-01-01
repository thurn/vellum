//! The damage of a stack of tokens, each of which is a source of its own: how many of them dealt it,
//! and the tokens that dealt less than the others.
//!
//! Implements: none. Matches damage triggers under the rules the trigger module declares.

use vellum_card::{DealtTo, Trigger, TriggerEvent};
use vellum_kernel::stacks::TokenMultiplicity as _;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::counts_each_source;
use crate::combat::damage::tokens_of;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::{Dealers, Event, MatchedEvent, Recipient};
use crate::stack::trigger::{ALSO_MATCHED, match_also, match_delayed_event, match_kind};
use crate::state::{ObjectRef, State};
use crate::table::GameTable;

/// How many tokens of the stack `source` dealt the damage that the event of `dealers` says it dealt to
/// `to`. "Each creature deals damage to itself" is one event of one token's damage for the whole
/// stack, each token of which dealt it to itself.
pub(in crate::stack::trigger) fn tokens_dealing<L: Layout>(
    s: &State<L>,
    source: ObjectRef<L>,
    to: Recipient<L>,
    dealers: Dealers<L>,
) -> u64 {
    if to == Recipient::Permanent(source) {
        tokens_of(s, source)
    } else {
        dealers.tokens()
    }
}

/// How many pairs of a token of the stack `source` that dealt damage and a token of the stack `to` that
/// it dealt damage to the event of `dealers` stands for. In combat, stacks that fight each other fight
/// one to one, so the larger stack holds the pairs. Other damage is dealt by each to each.
pub(in crate::stack::trigger) fn pairs<L: Layout>(
    s: &State<L>,
    source: ObjectRef<L>,
    to: Recipient<L>,
    dealers: Dealers<L>,
    combat: bool,
) -> u64 {
    let Recipient::Permanent(object) = to else {
        return dealers.tokens();
    };
    let dealt_it = tokens_of(s, object);
    if combat {
        tokens_dealing(s, source, to, dealers).max(dealt_it)
    } else {
        dealers.tokens().saturating_mul(dealt_it)
    }
}

/// How often the event `e` has the delayed ability with `trigger` trigger: once for each token of a
/// stack that deals damage, or that is dealt it, or for each of the [`pairs`] of both.
pub(in crate::stack::trigger) fn occurrences<L: Layout>(
    s: &State<L>,
    trigger: &Trigger,
    e: &MatchedEvent<L>,
) -> u64 {
    if let MatchedEvent::DealtTotal { tokens, .. } = *e {
        return tokens;
    }
    if let MatchedEvent::Damage {
        source,
        to,
        dealers,
        combat,
        ..
    } = *e
    {
        let to_a_permanent = matches!(
            trigger.event,
            TriggerEvent::DealsDamage {
                to: DealtTo::Permanent(_) | DealtTo::SoleTarget(_),
                ..
            }
        );
        return if to_a_permanent && !trigger.batched {
            pairs(s, source, to, dealers, combat)
        } else {
            tokens_dealing(s, source, to, dealers)
        };
    }
    let MatchedEvent::DealtDamage {
        source,
        to,
        dealers,
        combat,
        ..
    } = *e
    else {
        return 1;
    };
    if counts_each_source(trigger) {
        return pairs(s, source, to, dealers, combat);
    }
    match to {
        Recipient::Permanent(object) => tokens_of(s, object),
        Recipient::Player(_) => 1,
    }
}

/// The damage `e` as two events, where the last of the tokens that dealt it dealt less than the
/// others because an effect prevented or redirected some of it: the others' damage and the last
/// one's. `None` for any other event, and for damage to a stack of several tokens, whose
/// triggers count the tokens dealt it.
#[inline]
pub(in crate::stack::trigger) fn uneven<L: Layout>(
    s: &State<L>,
    e: &MatchedEvent<L>,
) -> Option<[MatchedEvent<L>; 2]> {
    if !L::Multiplicity::SUPPORTED {
        return None;
    }
    let (MatchedEvent::Damage {
        to,
        amount,
        dealers,
        ..
    }
    | MatchedEvent::DealtDamage {
        to,
        amount,
        dealers,
        ..
    }) = *e
    else {
        return None;
    };
    let parts = dealers.last_apart(amount.to_u64())?;
    if matches!(to, Recipient::Permanent(object) if tokens_of(s, object) > 1) {
        return None;
    }
    Some(parts.map(|(by, dealt)| {
        let mut part = *e;
        if let MatchedEvent::Damage {
            amount, dealers, ..
        }
        | MatchedEvent::DealtDamage {
            amount, dealers, ..
        } = &mut part
        {
            *amount = L::Count::try_from_u64(dealt).unwrap_or(*amount);
            *dealers = by;
        }
        part
    }))
}

/// Matches the damage event `e`, whose tokens dealt it as `parts` say ([`uneven`]), as
/// [`crate::stack::trigger::match_event`] matches any other: each part for the triggers on a source
/// that deals damage, and all of it once for those on being dealt damage.
#[cold]
#[inline(never)]
pub(in crate::stack::trigger) fn match_apart<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    e: &Event<L>,
    parts: &[MatchedEvent<L>; 2],
) -> Result<(), Full> {
    let heard = t.listens_anywhere();
    let k = parts[0].kind();
    if heard.hears(k) {
        for part in parts {
            match_kind(s, t, part)?;
        }
    }
    if heard.intersects(ALSO_MATCHED) {
        match_also(s, t, e, k, heard)?;
    }
    if !s.delayed().is_empty() {
        for part in parts {
            match_delayed_event(s, t, part)?;
        }
    }
    Ok(())
}
