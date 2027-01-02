//! What a permanent chooses to enter as a copy of, and the form it chooses to become.
//!
//! Implements: none. Asks the choices whose rules the parent module applies.

use vellum_card::prompt::Purpose;
use vellum_card::{Amount, CopyChange, CounterKind, Filter, Keywords, PaidAmount, Prompt, Types};
use vellum_kernel::copiable::additions::Addition;
use vellum_kernel::event::LinkedCopy;
use vellum_kernel::memos::Inherited;
use vellum_kernel::query::Copiable;

use super::super::{Move, answer};
use super::taken::Taken;
use super::{entering_player, entering_values, exiled_pair, named_copies};
use crate::actions::coins;
use crate::bitboard::Bitboard;
use crate::card::{Ability, AbilityIx, ExceptIx, FaceIx, Replaced, Rewrite};
use crate::continuous::layers;
use crate::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt};
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::profile::Stops;
use crate::replacement::event::{Entry, Sink};
use crate::state::{AbilityMask as _, Duration, State, Zone};
use crate::table::{Capability, GameTable};

/// What the object of `proposal` chooses first as it enters: what to copy, its form, and then the
/// opponent it enters under ([`super::control::under_chosen_opponent`]), which a copied ability
/// may ask. The copy choice is possible only in games whose card table has one. An effect that has the
/// object enter as a copy of a permanent it names ([`named_copies`]) is applied before the object's
/// own ability that may have it enter as a copy, which it no longer has as that copy, or after, if
/// only what it chose to copy is an object of the effect. A permanent that
/// enters as a copy of an X/X token enters with the token's X, since the effect that created
/// the token defined its size as a copiable value: the entry's X becomes the token's, which
/// the permanent remembers as it arrives ([`super::event::arrive`]). `batch` is the objects that move
/// together.
#[inline]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the permanent enters with (see CR 614.12)"
)]
pub(super) fn entering_copy<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    proposal: &mut Move<L>,
    batch: &[L::Slot],
) -> Result<Option<Taken<L>>, Full> {
    if !t.can(Capability::ChoosesAsEnters) {
        return Ok(None);
    }
    let mut taken: Option<Taken<L>> = None;
    let mut listing = proposal.slot;
    let named = named_copies::enters_as_named_copy(s, t);
    let mut applied = named_copies::Applied::<L>::new();
    let mut asked = false;
    loop {
        // What it would be on the battlefield now: a face-down object is no copy there.
        let copied =
            (taken.as_ref().map(Taken::values)).filter(|_| !proposal.entry.face.is_face_down());
        if named
            && let Some((values, kept)) =
                named_copies::next(s, t, sink, proposal, copied, &mut applied)?
        {
            (listing, asked) = (proposal.slot, false);
            let replaces_x = values.starts_with_loyalty_x(t);
            proposal.entry = proposal.entry.copying(kept, replaces_x);
            match &mut taken {
                Some(taken) => taken.layer(values, Duration::Indefinite),
                None => taken = Some(Taken::single(values, Duration::Indefinite)),
            }
            continue;
        }
        if asked {
            break;
        }
        asked = true;
        let (slot, entry) = (proposal.slot, proposal.entry);
        let says = layers::as_it_enters(s, t, slot, entry, copied)?;
        let Some(chosen) = copy_to_enter(s, t, sink, slot, entry, says, (None, batch))? else {
            break;
        };
        let chosen = copy_again(s, t, sink, proposal, chosen, (None, batch))?;
        listing = chosen.copied;
        // A starting loyalty is the copied permanent's even when it is 0. So is the X of a copy
        // that enters with counters for the X cast: the copied permanent's abilities see 0.
        let replaces_x = chosen.replaces_x || chosen.values.values().starts_with_loyalty_x(t);
        proposal.entry = proposal.entry.copying(chosen.kept, replaces_x);
        // "Enter tapped as a copy": tapped only if it copies something.
        proposal.entry.tapped |= chosen.tapped;
        // It enters with the counters, so what replaces the counters a permanent enters with,
        // which is applied after this, applies to them (see CR 707.9e).
        if let Some((kind, n)) = chosen.counters {
            (proposal.entry).enters_with(kind, n)?;
        }
        if let Some(n) = chosen.paired {
            (proposal.entry).enters_with(CounterKind::PlusOne, n)?;
        }
        for &(kind, types) in chosen.type_counters.0 {
            if chosen.type_counters.1.intersects(types) {
                (proposal.entry).enters_with(kind, L::Count::from(1))?;
            }
        }
        if chosen.copies_counters {
            super::copied_counters::give(s, sink, proposal, chosen.copied)?;
        }
        match &mut taken {
            Some(taken) => taken.extend(chosen.values),
            None => taken = Some(chosen.values),
        }
        if !named {
            break;
        }
    }
    // What it copies asks nothing of an object that enters face down (see CR 708.10).
    if taken.is_some() && proposal.entry.face.is_face_down() {
        return Ok(taken);
    }
    // Most permanents ask nothing as they enter: one look at the face spares both choices below.
    let values = taken.as_ref().map(Taken::values);
    let face = entering_values(s, t, proposal.slot, proposal.entry, values).face(t);
    if !face.asks_as_enters() {
        return Ok(taken);
    }
    form_to_enter(s, t, sink, proposal, &mut taken, listing)?;
    let values = taken.as_ref().map(Taken::values);
    super::control::under_chosen_opponent(s, t, sink, proposal, values)?;
    Ok(taken)
}

/// The last copy the object of `proposal` enters as, having chosen `chosen`, after those in
/// `before`. A copy may have an ability of its own that has it enter as a copy, as a Clone of
/// a Mockingbird has, which now applies to it (see [CR 616.1f]): "Once the chosen effect has
/// been applied, this process is repeated (taking into account only replacement or prevention
/// effects that would now be applicable) until there are no more left to apply." An ability
/// that has applied does not apply again (see [CR 614.5]), so a Clone of a Clone asks once.
/// What the earlier copy set for the object is replaced by the later one, but not the counters of a
/// pair of exiled cards ([`exiled_pair`]): they are no exception to the copy effect, and only
/// an exception is taken away (see CR 707.9e).
///
/// [CR 616.1f]: https://yawgatog.com/resources/magic-rules/#R6161f
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
#[cold]
#[inline(never)]
fn copy_again<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    proposal: &Move<L>,
    chosen: ChosenCopy<L>,
    (before, batch): (Option<&Copiers<'_>>, &[L::Slot]),
) -> Result<ChosenCopy<L>, Full> {
    let applied = Copiers {
        ability: chosen.ability,
        before,
    };
    let entry = proposal.entry.copying(chosen.kept, chosen.replaces_x);
    // A face-down object is no copy (see CR 708.10).
    if entry.face.is_face_down() {
        return Ok(chosen);
    }
    let copied = Some(chosen.values.values());
    let applied = (Some(&applied), batch);
    let Some(mut next) = copy_to_enter(s, t, sink, proposal.slot, entry, copied, applied)? else {
        return Ok(chosen);
    };
    let mut values = chosen.values;
    values.extend(next.values);
    next.values = values;
    next.tapped |= chosen.tapped;
    // The earlier copy's counters are lost with it (see CR 707.9e), but the X the later one's
    // abilities see is still not the one cast.
    next.replaces_x |= chosen.replaces_x;
    next.paired = next.paired.or(chosen.paired);
    copy_again(s, t, sink, proposal, next, applied)
}

/// The abilities that have had an entering object enter as a copy, the latest first.
struct Copiers<'a> {
    ability: &'static Ability,
    before: Option<&'a Copiers<'a>>,
}

impl Copiers<'_> {
    fn has(&self, ability: &'static Ability) -> bool {
        std::ptr::eq(self.ability, ability) || self.before.is_some_and(|b| b.has(ability))
    }
}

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
/// forms: the entering permanent, or the one it copies ([`shown_with_face`]).
///
/// Where a coin decides the form ([`Rewrite::EntersAsFlippedForm`]), that player flips it here instead
/// (see CR 705.2), so the players see the coin before the permanent. A permanent that enters as a copy
/// of one with such a form has that form and then the one of its own coin.
///
/// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the permanent enters with (see CR 614.12)"
)]
fn form_to_enter<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    proposal: &Move<L>,
    copied: &mut Option<Taken<L>>,
    listing: L::Slot,
) -> Result<(), Full> {
    let (slot, entry) = (proposal.slot, proposal.entry);
    let copy = copied.as_ref().map(Taken::values);
    let values = entering_values(s, t, slot, entry, copy);
    let face = values.face(t);
    let Some((n, ability, rewrite, forms)) = (0u8..).zip(face.abilities).find_map(|(n, a)| {
        let r = a.replacement()?;
        (r.replaces == vellum_card::Replaced::ThisEnters)
            .then(|| r.rewrite.forms())
            .flatten()
            .map(|forms| (n, a, r.rewrite, forms))
    }) else {
        return Ok(());
    };
    if layers::lost_entering(s, t, slot, entry, face, copy)?.contains(AbilityIx::new(n)) {
        return Ok(());
    }
    let player = entering_player(s, slot, entry.controller);
    let (card, face_up) = values.record(t);
    let form = if let Rewrite::EntersAsFlippedForm(&[heads, tails]) = rewrite {
        let source = s.object_ref(slot);
        if coins::flip_face(&mut Game::new(s, t, sink), player, source)? {
            heads
        } else {
            tails
        }
    } else {
        let shown = shown_with_face(s, t, listing, (card, face_up));
        chosen_form(s, sink, player, forms, shown)?
    };
    crate::coverage::hit(ability);
    let form = Addition::new(card, face_up, form);
    let values = (values.recorded(t)).with_addition_read(form, t, &s.words_as_spell(slot))?;
    match copied {
        Some(taken) => taken.set_values(values),
        None => *copied = Some(Taken::single(values, Duration::Indefinite)),
    }
    Ok(())
}

/// The one of `forms` that `player` chooses, whose words the object in `shown` has
/// ([`Rewrite::EntersAsForm`]).
fn chosen_form<L: Layout>(
    s: &State<L>,
    sink: &mut Sink<L>,
    player: Seat,
    forms: &[ExceptIx],
    shown: L::Slot,
) -> Result<ExceptIx, Full> {
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    for form in forms {
        options.push(Opt::Number(L::Count::from(form.get())))?;
    }
    let prompt = Prompt::new(Purpose::Form);
    let d = Decision::options(player, DecisionKind::Mode, options, prompt)
        .about(Bitboard::single(shown));
    let choice = answer(s, sink, &d)?;
    Ok((choice.as_index())
        .and_then(|i| forms.get(i))
        .copied()
        .unwrap_or(forms[0]))
}

/// The object whose face shows the players what they choose among as a permanent enters with the
/// card and face of `record`: `listing` where it has that face, or else another object that does,
/// such as the permanent the entering one copies. A token that is still being created is seen by
/// no player yet, and a permanent that enters as a copy still shows its own card.
#[cold]
pub(crate) fn shown_with_face<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    listing: L::Slot,
    record: (L::Card, FaceIx),
) -> L::Slot {
    let same = |slot: &L::Slot| s.copiable(*slot).record(t) == record;
    if s.object(listing).zone() != Zone::Nowhere && same(&listing) {
        return listing;
    }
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
/// ([`Rewrite::EnterAsCopy`], [`Rewrite::EnterAsCopyWithCounter`], [`Rewrite::EnterAsCopyGaining`],
/// [`Rewrite::EnterAsCopyWithCounters`], [`Rewrite::EnterAsCopyWithCopiedCounters`]), or exiles two
/// cards and chooses one of them ([`Rewrite::CopyOneExilePair`]): those of the chosen permanent, with their own exceptions, and
/// the exception of the ability after them (see [CR 707.9b]): "The final set of values for that
/// characteristic becomes part of the copiable values of the copy." So a copy of a copy takes
/// what the copied permanent copied (see [CR 707.3]): "Objects that copy the object will use the
/// new copiable values." Beside them, what a copy of the chosen permanent remembers
/// ([`inherited`](crate::zones::tokens::inherited)).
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
/// characteristics. `copied` is what an effect has already had it copy ([`named_copies`]), whose
/// ability this then is.
///
/// [CR 707.9b]: https://yawgatog.com/resources/magic-rules/#R7079b
/// [CR 707.3]: https://yawgatog.com/resources/magic-rules/#R7073
/// [CR 616.1c]: https://yawgatog.com/resources/magic-rules/#R6161c
/// [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a
#[cold]
#[inline(never)]
fn copy_to_enter<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    entry: Entry<L>,
    copied: Option<Copiable<L>>,
    (applied, batch): (Option<&Copiers<'_>>, &[L::Slot]),
) -> Result<Option<ChosenCopy<L>>, Full> {
    let Some(offer) = Offer::of(s, t, slot, entry, copied)? else {
        return Ok(None);
    };
    if applied.is_some_and(|applied| applied.has(offer.ability)) {
        return Ok(None);
    }
    if applied.is_none() && !sink.copied_counters.is_empty() {
        super::copied_counters::forget(sink, slot);
    }
    let player = entering_player(s, slot, entry.controller);
    let (copied, paired) = if offer.pair {
        let elected = exiled_pair::elect(s, t, sink, (slot, player), offer.of, batch)?;
        let Some((copied, counters)) = elected else {
            return Ok(None);
        };
        (copied, Some(counters))
    } else {
        let d = offer.decision(s, t, slot, entry)?;
        let choice = answer(s, sink, &d).inspect_err(|_| {
            if s.profile().stops == Stops::Forced {
                sink.asking.mark_enter_as_copy();
            }
        })?;
        let Some(Opt::Object(copied)) = d.candidates.option(choice) else {
            return Ok(None);
        };
        (copied, None)
    };
    crate::coverage::hit(offer.ability);
    let (values, kept, if_creature, types) = offer.values_of(s, t, slot, entry, copied)?;
    // A choice made again, as when the move paused to ask, takes the earlier one's place.
    if applied.is_none() {
        sink.linked.retain(|linked| linked.copier != slot);
    }
    if offer.when_you_do.is_some() || !offer.gains.is_empty() {
        let (card, face) = offer.own.record(t);
        sink.linked.push(LinkedCopy {
            copier: slot,
            card,
            face,
            ability: offer.when_you_do,
            gains: offer.gains,
            controller: player,
            copied: s.object_ref(copied),
        });
    }
    Ok(Some(ChosenCopy {
        values: Taken::single(values, crate::continuous::lasting(offer.duration, player)),
        kept,
        copied,
        ability: offer.ability,
        tapped: offer.tapped,
        replaces_x: offer.counted.is_some(),
        counters: (offer.counter_with(s, t, copied, player))
            .map(|kind| (kind, L::Count::from(1)))
            .or(if_creature.map(|(kind, n)| (kind, L::Count::from(n))))
            .or(offer.counted_with(entry)),
        type_counters: (offer.type_counters, types),
        copies_counters: offer.copies_counters,
        paired,
    }))
}

/// The question a land being played asks before it enters, whether to enter as a copy and of
/// what ([`Pending::EnterCopying`](crate::state::Pending::EnterCopying)): the one its entering
/// asks again ([`copy_to_enter`]), of the card it is `already` a copy of if an effect made it one.
/// `None` when the land has no such replacement, or would not
/// have it on the battlefield.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the permanent enters with (see CR 614.12)"
)]
pub(crate) fn copy_question<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: Entry<L>,
    already: Option<Copiable<L>>,
) -> Result<Option<Decision<L>>, Full> {
    if let Some(offer) = Offer::of(s, t, slot, entry, already)?.filter(|offer| !offer.pair) {
        return offer.decision(s, t, slot, entry).map(Some);
    }
    // A land that may be shown a card asks here too, and the card shown takes the place of
    // the card copied.
    let face = entering_values(s, t, slot, entry, already).face(t);
    let player = entering_player(s, slot, entry.controller);
    crate::replacement::reveal_question(s, t, slot, player, face)
}

/// The copiable values the land in `slot` enters with once its controller chose to have it
/// enter as a copy of the object in `copied` ([`copy_question`]).
#[cold]
#[inline(never)]
pub(crate) fn values_copied<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: Entry<L>,
    (already, copied): (Option<Copiable<L>>, L::Slot),
) -> Result<Option<Copiable<L>>, Full> {
    let Some(offer) = Offer::of(s, t, slot, entry, already)? else {
        return Ok(None);
    };
    Ok(Some(offer.values_of(s, t, slot, entry, copied)?.0))
}

/// The replacement that may have an object enter as a copy ([`Rewrite::EnterAsCopy`]), with
/// the values it enters with otherwise.
struct Offer<L: Layout> {
    own: Copiable<L>,
    ability: &'static Ability,
    of: &'static Filter,
    zone: Zone,
    tapped: bool,
    except: Option<ExceptIx>,
    when_you_do: Option<AbilityIx>,
    duration: vellum_card::Duration,
    /// The counter it enters with if what it copies passes the filter
    /// ([`Rewrite::EnterAsCopyWithCounter`]).
    counter: Option<(CounterKind, &'static Filter)>,
    /// The keyword the copied permanent must lack for the exception to apply
    /// ([`Rewrite::EnterAsCopyGaining`]).
    unless: Option<vellum_card::ability::CounterKeyword>,
    /// One counter for each of these whose types the permanent entering as the copy would have.
    type_counters: &'static [(CounterKind, Types)],
    /// The counters it enters with as the chosen copy, and how many
    /// ([`Rewrite::EnterAsCopyWithCounters`]).
    counted: Option<(CounterKind, &'static Amount)>,
    /// Whether it enters with the counters of the chosen permanent
    /// ([`Rewrite::EnterAsCopyWithCopiedCounters`]).
    copies_counters: bool,
    /// The keywords it gains until end of turn if it copies something
    /// ([`Rewrite::EnterAsCopyThenGain`]).
    gains: Keywords,
    /// Whether two of the cards are exiled and one of them copied ([`Rewrite::CopyOneExilePair`]).
    pair: bool,
}

impl<L: Layout> Offer<L> {
    /// The replacement of the object in `slot`, entering as `entry` says and as a copy of `copied` if
    /// it is one already, if it has one and
    /// would have it on the battlefield ([`layers::lost_entering`]).
    #[allow(
        clippy::disallowed_methods,
        reason = "reads the face the permanent enters with (see CR 614.12)"
    )]
    fn of(
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
        entry: Entry<L>,
        copied: Option<Copiable<L>>,
    ) -> Result<Option<Offer<L>>, Full> {
        let own = entering_values(s, t, slot, entry, copied);
        let face = own.face(t);
        let found = (0u8..).zip(face.abilities).find_map(|(n, ability)| {
            let replacement = ability.replacement()?;
            // What it does as it is turned face up is not something it does as it enters.
            if replacement.replaces == Replaced::ThisTurnedFaceUp {
                return None;
            }
            let rewrite = replacement.rewrite;
            let plain = Offer {
                own,
                ability,
                of: &Filter::Any,
                zone: Zone::Battlefield,
                tapped: false,
                except: None,
                when_you_do: None,
                duration: vellum_card::Duration::Indefinite,
                counter: None,
                unless: None,
                type_counters: &[],
                counted: None,
                copies_counters: false,
                gains: Keywords::NONE,
                pair: false,
            };
            let offer = if let Rewrite::EnterAsCopy {
                of,
                zone,
                tapped,
                except,
                when_you_do,
                duration,
                type_counters,
            } = rewrite
            {
                Offer {
                    of,
                    zone,
                    tapped,
                    except,
                    when_you_do,
                    duration,
                    type_counters,
                    ..plain
                }
            } else if let Rewrite::EnterAsCopyWithCounter {
                of,
                counter,
                if_copied,
            } = rewrite
            {
                Offer {
                    of,
                    counter: Some((counter, if_copied)),
                    ..plain
                }
            } else if let Rewrite::EnterAsCopyGaining { of, except, unless } = rewrite {
                Offer {
                    of,
                    except: Some(except),
                    unless: Some(unless),
                    ..plain
                }
            } else if let Rewrite::EnterAsCopyThenGain { of, zone, keywords } = rewrite {
                Offer {
                    of,
                    zone,
                    gains: keywords,
                    ..plain
                }
            } else if let Rewrite::EnterAsCopyWithCounters { of, kind, count } = rewrite {
                Offer {
                    of,
                    counted: Some((kind, count)),
                    ..plain
                }
            } else if let Rewrite::EnterAsCopyWithCopiedCounters { of, except } = rewrite {
                Offer {
                    of,
                    except,
                    copies_counters: true,
                    ..plain
                }
            } else if let Rewrite::CopyOneExilePair { filter } = rewrite {
                Offer {
                    of: filter,
                    zone: Zone::Graveyard,
                    pair: true,
                    ..plain
                }
            } else {
                return None;
            };
            Some((AbilityIx::new(n), offer))
        });
        let Some((n, offer)) = found else {
            return Ok(None);
        };
        // "Raid — If you attacked this turn, you may have this creature enter as a copy": with
        // the condition false, nothing is offered (see CR 614.12).
        let controller = entering_player(s, slot, entry.controller);
        if !super::condition::holds(s, t, slot, controller, &entry, offer.ability) {
            return Ok(None);
        }
        let lost = layers::lost_entering(s, t, slot, entry, face, copied)?;
        Ok((!lost.contains(n)).then_some(offer))
    }

    /// Asks the prospective controller which object to copy, if any.
    fn decision(
        &self,
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
        entry: Entry<L>,
    ) -> Result<Decision<L>, Full> {
        let player = entering_player(s, slot, entry.controller);
        let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
        options.push(Opt::Done)?;
        let eligible = copyable(s, t, slot, entry, player, (self.of, self.zone));
        Candidates::<L>::extend_options(&mut options, eligible, |out, p| out.push(Opt::Object(p)))?;
        Ok(Decision::options(
            player,
            DecisionKind::ChooseUpTo,
            options,
            Prompt::new(Purpose::EnterAsCopy).most(1),
        )
        .about(Bitboard::single(slot)))
    }

    /// The counter it enters with as a copy of the permanent in `copied`, if that permanent passes
    /// the filter that asks, read for `player`, whose permanent it will be (see [CR 707.9e]): "Some
    /// replacement effects that generate copy effects include an exception that's an additional
    /// effect rather than a modification of the affected object's characteristics." It is no
    /// copiable value.
    ///
    /// [CR 707.9e]: https://yawgatog.com/resources/magic-rules/#R7079e
    fn counter_with(
        &self,
        s: &State<L>,
        t: &GameTable,
        copied: L::Slot,
        player: Seat,
    ) -> Option<CounterKind> {
        let (kind, if_copied) = self.counter?;
        (if_copied.matches(s, t, copied, player, &crate::card::Words::NONE)).then_some(kind)
    }

    /// The counters it enters with as the chosen copy, counted for the object that enters as
    /// `entry` says: its X is the one it was cast with, and 0 if it was not cast (see CR 107.3m).
    fn counted_with(&self, entry: Entry<L>) -> Option<(CounterKind, L::Count)> {
        let (kind, count) = self.counted?;
        // The card table holds no count but a fixed number and X.
        let n = if let Amount::Fixed(n) = *count {
            L::Count::from(n)
        } else {
            entry.x
        };
        Some((kind, n))
    }

    /// The values of a copy of the object in `copied` with the replacement's exception, the
    /// X an X/X token's copy takes with them, and the counters the object in `slot`, entering as
    /// `entry` says, enters with if it would be a creature as that copy
    /// ([`CopyChange::IfCreature`]), whose exception the values then have too.
    fn values_of(
        &self,
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
        entry: Entry<L>,
        copied: L::Slot,
    ) -> Result<Copied<L>, Full> {
        let mut copy = s
            .copiable_to_copy(copied)
            .recorded(t)
            .with_flipped_status(t, false)
            .as_entering(t);
        let kept = crate::zones::tokens::inherited(t, copy, s.inherited(t, copied));
        let mut counters = None;
        // "Except if this creature was embalmed": asked of the object's own values, not of
        // those it takes from a copy.
        let applies = !self.ability.is_only_if_embalmed()
            || (entering_values(s, t, slot, entry, None).additions())
                .any(|addition| addition.changes(t) == vellum_card::EMBALMED.0);
        // "If that creature doesn't have vanishing": asked of the permanent copied, as it is now.
        let applies = applies
            && !(self.unless)
                .is_some_and(|keyword| crate::filter::has_counter_keyword(s, t, copied, keyword));
        if let Some(except) = self.except.filter(|_| applies) {
            let (card, face) = self.own.record(t);
            let addition = Addition::listed(t, card, face, except);
            // The exception is text of the entering permanent as it would exist on the battlefield,
            // a permanent whose words may be changed (see CR 612.1).
            let words = s.words_as_spell(slot);
            let own = entering_values(s, t, slot, entry, None);
            copy = copy.with_addition_of(addition, t, &words, own)?;
            if let Some(&CopyChange::IfCreature {
                except: then,
                counter: kind,
                count,
            }) = addition
                .changes(t)
                .iter()
                .find(|change| matches!(change, CopyChange::IfCreature { .. }))
            {
                let entry = Entry {
                    controller: Some(entering_player(s, slot, entry.controller)),
                    ..entry.copying(kept, false)
                };
                let would_be = layers::entering::as_it_would_exist(s, t, slot, entry, Some(copy))?;
                if would_be.types.intersects(Types::CREATURE) {
                    let then = Addition::listed(t, card, face, then);
                    copy = copy.with_addition_read(then, t, &words)?;
                    counters = Some((kind, count));
                }
            }
        }
        let mut types = Types::NONE;
        if !self.type_counters.is_empty() {
            let entry = Entry {
                controller: Some(entering_player(s, slot, entry.controller)),
                ..entry.copying(kept, false)
            };
            types = layers::entering::as_it_would_exist(s, t, slot, entry, Some(copy))?.types;
        }
        Ok((copy, kept, counters, types))
    }
}

/// What [`Offer::values_of`] finds: the copiable values, what a copy remembers with them, and the counters a creature
/// enters with.
type Copied<L> = (Copiable<L>, Inherited<L>, Option<(CounterKind, u8)>, Types);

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

/// What a permanent chose to enter as a copy of ([`copy_to_enter`]).
struct ChosenCopy<L: Layout> {
    /// The copiable values it enters with, and how long it has them.
    values: Taken<L>,
    /// What it remembers with them.
    kept: Inherited<L>,
    /// The object it copies.
    copied: L::Slot,
    /// The ability that had it enter as a copy.
    ability: &'static Ability,
    /// Whether the copy enters tapped, as "enter tapped as a copy" says.
    tapped: bool,
    /// The counters it enters with and how many, as an exception to the copy
    /// ([`Offer::counter_with`], [`CopyChange::IfCreature`], [`Offer::counted_with`]).
    counters: Option<(CounterKind, L::Count)>,
    /// Whether the X in [`ChosenCopy::kept`] is the entry's X even when it is 0.
    replaces_x: bool,
    /// [`Offer::type_counters`], with the types the copy would have.
    type_counters: (&'static [(CounterKind, Types)], Types),
    /// [`Offer::copies_counters`].
    copies_counters: bool,
    /// The +1/+1 counters it enters with for the other card of a pair ([`Offer::pair`]).
    paired: Option<L::Count>,
}

/// Evaluates the amount in an entering-as-a-copy filter ([`vellum_card::StatValue::Amount`])
/// before the permanent enters (CR 614.12): `PaidAmount::ManaSpent(Objects::This)` reads the mana
/// spent carried from the stack spell on [`Entry`].
#[cold]
#[inline(never)]
fn copy_filter_amount<L: Layout>(entry: Entry<L>, amount: Amount) -> u32 {
    if let Amount::Paid(PaidAmount::ManaSpent(vellum_card::Objects::This)) = amount {
        entry.mana_spent
    } else if let Amount::X = amount {
        vellum_kernel::UnsignedNumber::to_u32_saturating(entry.x)
    } else if let Amount::Fixed(n) = amount {
        u32::from(n)
    } else {
        0
    }
}
