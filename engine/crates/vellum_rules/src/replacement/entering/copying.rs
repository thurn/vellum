//! What a permanent chooses to enter as a copy of.
//!
//! Implements: none. Asks the choice whose rules the parent module applies.

use vellum_card::prompt::Purpose;
use vellum_card::{Amount, Filter, Prompt};
use vellum_kernel::copiable::additions::Addition;
use vellum_kernel::event::LinkedCopy;
use vellum_kernel::query::Copiable;

use super::super::{Move, answer};
use super::{entering_player, entering_values};
use crate::bitboard::Bitboard;
use crate::card::{AbilityIx, Rewrite};
use crate::continuous::layers;
use crate::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt};
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::profile::Stops;
use crate::replacement::event::{Entry, Sink};
use crate::state::{AbilityMask as _, State, Zone};
use crate::table::{Capability, GameTable};

/// The copy choice is possible only in games whose card table has one. A permanent that
/// enters as a copy of an X/X token enters with the token's X, since the effect that created
/// the token defined its size as a copiable value: the entry's X becomes the token's, which
/// the permanent remembers as it arrives ([`super::event::arrive`]).
#[inline]
pub(in crate::replacement) fn entering_copy<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    proposal: &mut Move<L>,
) -> Result<Option<Copiable<L>>, Full> {
    if !t.can(Capability::ChoosesAsEnters) {
        return Ok(None);
    }
    let Some((values, x)) = copy_to_enter(s, t, sink, proposal.slot, proposal.entry)? else {
        return Ok(None);
    };
    if !vellum_kernel::Number::is_zero(x) {
        proposal.entry.x = x;
    }
    Ok(Some(values))
}

/// The copiable values the object in `slot` enters as a copy of, if it has a replacement that
/// may have it enter as one and its prospective controller chooses a permanent
/// ([`Rewrite::EnterAsCopy`]): those of the chosen permanent, with their own exceptions, and
/// the exception of the ability after them (see [CR 707.9b]): "The final set of values for that
/// characteristic becomes part of the copiable values of the copy." So a copy of a copy takes
/// what the copied permanent copied (see [CR 707.3]): "Objects that copy the object will use the
/// new copiable values." Beside them, the chosen permanent's X if they are an X/X token's
/// ([`sized_x`](crate::zones::tokens::sized_x)), and otherwise 0.
///
/// The choice comes before the other replacements of entering ([CR 616.1c]): "If any of the
/// replacement and/or prevention effects would cause an object to become a copy of another
/// object as it enters the battlefield, one of them must be chosen." It is a choice made before
/// the permanent enters ([CR 614.12a]), among the permanents on the battlefield the filter
/// accepts, read for that controller. Objects entering in the same batch are still off the
/// battlefield. The permanent is chosen without a target, so hexproof and protection do not
/// stop it. A replacement that copies a card in a graveyard offers those of every player's
/// graveyard instead, less the entering object itself, which may be coming from one. If the
/// controller declines, remaining replacements see the object's uncopied
/// characteristics.
///
/// [CR 707.9b]: https://yawgatog.com/resources/magic-rules/#R7079b
/// [CR 707.3]: https://yawgatog.com/resources/magic-rules/#R7073
/// [CR 616.1c]: https://yawgatog.com/resources/magic-rules/#R6161c
/// [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the permanent enters with (see CR 614.12)"
)]
fn copy_to_enter<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    entry: Entry<L>,
) -> Result<Option<ChosenCopy<L>>, Full> {
    let values = entering_values(s, t, slot, entry, None);
    let face = values.face(t);
    let Some((n, ability, of, zone, except, when_you_do)) =
        (0u8..)
            .zip(face.abilities)
            .find_map(|(n, a)| match a.replacement()?.rewrite {
                Rewrite::EnterAsCopy {
                    of,
                    zone,
                    except,
                    when_you_do,
                } => Some((n, a, of, zone, except, when_you_do)),
                Rewrite::None
                | Rewrite::ToZone(_)
                | Rewrite::ToZoneWithCounter(..)
                | Rewrite::ExileLinked
                | Rewrite::EntersTapped
                | Rewrite::EntersUntapped
                | Rewrite::PlusToken(_)
                | Rewrite::WinFlips
                | Rewrite::EntersPrepared
                | Rewrite::BecomesDay
                | Rewrite::Sunburst
                | Rewrite::ForEach { .. }
                | Rewrite::Tribute(_)
                | Rewrite::LookAtHand(_)
                | Rewrite::MayAddCounter { .. }
                | Rewrite::EntersTappedUnlessFewLands(_)
                | Rewrite::EntersTappedUnlessYouControl(..)
                | Rewrite::EntersTappedUnlessPayLife(_)
                | Rewrite::EntersWithCounters(..)
                | Rewrite::Instead
                | Rewrite::Also
                | Rewrite::Dredge(_)
                | Rewrite::Choose(..)
                | Rewrite::MaySkipTurnToUntap
                | Rewrite::Multiply(_)
                | Rewrite::MayCreateCopiesOf(_)
                | Rewrite::Madness
                | Rewrite::RevealAndShuffleIntoLibrary
                | Rewrite::DealtTo(_)
                | Rewrite::PreventAll
                | Rewrite::PreventAndAddCounters(_)
                | Rewrite::PreventAndMill(_)
                | Rewrite::EntersUnless { .. }
                | Rewrite::PlusAmount(_)
                | Rewrite::AtLeast(_)
                | Rewrite::Plus(_) => None,
            })
    else {
        return Ok(None);
    };
    if layers::lost_entering(s, t, slot, entry, face, None)?.contains(AbilityIx::new(n)) {
        return Ok(None);
    }
    let player = entering_player(s, slot, entry.controller);
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    options.push(Opt::Done)?;
    let eligible = copyable(s, t, slot, entry, player, (of, zone));
    Candidates::<L>::extend_options(&mut options, eligible, |out, p| out.push(Opt::Object(p)))?;
    let d = Decision::options(
        player,
        DecisionKind::ChooseUpTo,
        options,
        Prompt::new(Purpose::EnterAsCopy).most(1),
    )
    .about(Bitboard::single(slot));
    let choice = answer(s, sink, &d).inspect_err(|_| {
        if s.profile().stops == Stops::Forced {
            sink.asking.mark_enter_as_copy();
        }
    })?;
    let Some(Opt::Object(copied)) = d.candidates.option(choice) else {
        return Ok(None);
    };
    crate::coverage::hit(ability);
    let mut copy = s
        .copiable(copied)
        .recorded(t)
        .with_flipped_status(t, false)
        .as_entering(t);
    let x = crate::zones::tokens::sized_x(t, copy, s.x_of(copied));
    let (card, face) = values.record(t);
    if let Some(except) = except {
        copy = copy.with_addition(Addition::new(card, face, except))?;
    }
    // A choice made again, as when the move paused to ask, takes the earlier one's place.
    sink.linked.retain(|linked| linked.copier != slot);
    if let Some(ability) = when_you_do {
        sink.linked.push(LinkedCopy {
            copier: slot,
            card,
            face,
            ability,
            controller: player,
            copied: s.object_ref(copied),
        });
    }
    Ok(Some((copy, x)))
}

/// The objects of `zone`, the battlefield or every graveyard, that the filter `of` lets the
/// object in `slot` enter as a copy of, read for `player`, who chooses: never itself.
fn copyable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: Entry<L>,
    player: Seat,
    (of, zone): (&Filter, Zone),
) -> Bitboard<L::Slot> {
    let words = crate::card::Words::NONE;
    let limit = of
        .reads_amount()
        .map(|amount| copy_filter_amount(entry, *amount));
    // The battlefield's list has no phased-out permanent (see CR 702.26b).
    let among = if zone == Zone::Battlefield {
        s.battlefield().iter().copied().collect()
    } else {
        s.in_zone(zone)
    };
    among.filter(|p| {
        p != slot
            && match limit {
                Some(x) => of.matches_x(s, t, p, player, &words, x),
                None => of.matches(s, t, p, player, &words),
            }
    })
}

/// The copiable values a permanent chose to enter as a copy of, and the X it takes with them
/// ([`copy_to_enter`]).
type ChosenCopy<L> = (Copiable<L>, <L as Layout>::Count);

/// Evaluates the amount in an entering-as-a-copy filter ([`vellum_card::StatValue::Amount`])
/// before the permanent enters (CR 614.12): `Amount::ManaSpent(Objects::This)` reads the mana
/// spent carried from the stack spell on [`Entry`].
#[cold]
#[inline(never)]
fn copy_filter_amount<L: Layout>(entry: Entry<L>, amount: Amount) -> u32 {
    if let Amount::ManaSpent(vellum_card::Objects::This) = amount {
        entry.mana_spent
    } else if let Amount::X = amount {
        vellum_kernel::UnsignedNumber::to_u32_saturating(entry.x)
    } else if let Amount::Fixed(n) = amount {
        u32::from(n)
    } else {
        0
    }
}
