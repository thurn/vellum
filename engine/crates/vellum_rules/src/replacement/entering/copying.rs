//! What a permanent chooses to enter as a copy of, and the form it chooses to become.
//!
//! Implements: none. Asks the choices whose rules the parent module applies.

use vellum_card::prompt::Purpose;
use vellum_card::{Amount, Filter, Prompt};
use vellum_kernel::copiable::additions::Addition;
use vellum_kernel::event::LinkedCopy;
use vellum_kernel::query::Copiable;

use super::super::{Move, answer};
use super::{entering_player, entering_values};
use crate::bitboard::Bitboard;
use crate::card::{AbilityIx, FaceIx, Rewrite};
use crate::continuous::layers;
use crate::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt};
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::profile::Stops;
use crate::replacement::event::{Entry, Sink};
use crate::state::{AbilityMask as _, Duration, State, Zone};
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
) -> Result<Option<Taken<L>>, Full> {
    if !t.can(Capability::ChoosesAsEnters) {
        return Ok(None);
    }
    let mut taken = None;
    let mut listing = proposal.slot;
    if let Some((copy, x, copied)) = copy_to_enter(s, t, sink, proposal.slot, proposal.entry)? {
        listing = copied;
        if !vellum_kernel::Number::is_zero(x) {
            proposal.entry.x = x;
        }
        taken = Some(copy);
    }
    let Some(form) = form_to_enter(s, t, sink, proposal, taken, listing)? else {
        return Ok(taken);
    };
    Ok(Some(form))
}

/// The copiable values an entering permanent takes, and how long it has them.
pub(in crate::replacement) type Taken<L> = (Copiable<L>, Duration);

/// The copiable values of the object of `proposal` in the form its prospective controller
/// chooses for it, if the face it enters with has it become one of several
/// ([`Rewrite::EntersAsForm`]): its own values, or with `copied` those it takes as a copy, and
/// the form's exception after them. What such an ability sets is part of the copiable values
/// (see [CR 707.2]): "The copiable values are the values derived from the text printed on the
/// object ... as modified by other copy effects, by its face-down status, and by “as . . .
/// enters” and “as . . . is turned face up” abilities that set power and toughness (and may also
/// set additional characteristics)." So the choice of a permanent that enters as a copy of one
/// with a form comes after that form: its power and toughness are the ones chosen last, and it
/// has the keywords of both.
///
/// The choice is made before the permanent enters (see CR 614.12a), once what it copies is known,
/// and lasts as long as those values do. It is not optional. An ability it would not have on the
/// battlefield does not apply ([`layers::lost_entering`], see CR 614.12), and an object that
/// enters face down has none. The decision is about the object in `listing`, whose face says the
/// forms: the entering permanent, or the one it copies ([`shown_with_forms`]).
///
/// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the permanent enters with (see CR 614.12)"
)]
fn form_to_enter<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    proposal: &Move<L>,
    copied: Option<Taken<L>>,
    listing: L::Slot,
) -> Result<Option<Taken<L>>, Full> {
    let (slot, entry) = (proposal.slot, proposal.entry);
    let (copy, duration) = match copied {
        Some((values, duration)) => (Some(values), duration),
        None => (None, Duration::Indefinite),
    };
    let values = entering_values(s, t, slot, entry, copy);
    let face = values.face(t);
    let Some((n, ability, forms)) = (0u8..)
        .zip(face.abilities)
        .find_map(|(n, a)| Some((n, a, a.replacement()?.rewrite.forms()?)))
    else {
        return Ok(None);
    };
    if layers::lost_entering(s, t, slot, entry, face, copy)?.contains(AbilityIx::new(n)) {
        return Ok(None);
    }
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    for form in forms {
        options.push(Opt::Number(L::Count::from(form.get())))?;
    }
    let player = entering_player(s, slot, entry.controller);
    let (card, face_up) = values.record(t);
    let d = Decision::options(
        player,
        DecisionKind::Mode,
        options,
        Prompt::new(Purpose::Form),
    )
    .about(Bitboard::single(shown_with_forms(
        s,
        t,
        listing,
        (card, face_up),
    )));
    let choice = answer(s, sink, &d)?;
    let form = (choice.as_index())
        .and_then(|i| forms.get(i))
        .copied()
        .unwrap_or(forms[0]);
    crate::coverage::hit(ability);
    let values = (values.recorded(t)).with_addition(Addition::new(card, face_up, form))?;
    Ok(Some((values, duration)))
}

/// The object that shows the players the forms to choose among: `listing`, or for a token that is
/// still being created, which no player sees yet, another object with the same face, such as the
/// permanent it copies.
fn shown_with_forms<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    listing: L::Slot,
    record: (L::Card, FaceIx),
) -> L::Slot {
    if s.object(listing).zone() != Zone::Nowhere {
        return listing;
    }
    let same = |slot: &L::Slot| s.copiable(*slot).record(t) == record;
    let elsewhere = || {
        [Zone::Graveyard, Zone::Exile, Zone::Stack]
            .into_iter()
            .find_map(|zone| s.in_zone(zone).filter(|slot| same(&slot)).min(|slot| slot))
    };
    (s.battlefield().iter().copied())
        .find(same)
        .or_else(elsewhere)
        .unwrap_or(listing)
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
    let Some((n, ability, of, zone, except, when_you_do, duration)) = (0u8..)
        .zip(face.abilities)
        .find_map(|(n, a)| match a.replacement()?.rewrite {
            Rewrite::EnterAsCopy {
                of,
                zone,
                except,
                when_you_do,
                duration,
            } => Some((n, a, of, zone, except, when_you_do, duration)),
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
            | Rewrite::EntersAsForm(_)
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
    let taken = (copy, crate::continuous::lasting(duration, player));
    Ok(Some((taken, x, copied)))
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

/// The copiable values a permanent chose to enter as a copy of and how long it has them, the X it
/// takes with them, and the object it copies ([`copy_to_enter`]).
type ChosenCopy<L> = (Taken<L>, <L as Layout>::Count, <L as Layout>::Slot);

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
