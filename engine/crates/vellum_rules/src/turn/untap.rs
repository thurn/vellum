//! The untap step's turn-based action: which permanents untap, together, as it begins.
//!
//! Implements: CR 502.3

use vellum_card::{Governed, Objects, Types, Words};
use vellum_kernel::Number as _;
use vellum_kernel::rule_changes::RuleKind;

use super::untap_choice;
use crate::bitboard::Bitboard;
use crate::card::{Ability, Replaced, Replacement, Rewrite};
use crate::combat;
use crate::continuous::{layers, rule_change};
use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::objects::phasing;
use crate::replacement;
use crate::replacement::event::{self, EventKind, ReplacementKind, Sink};
use crate::stack::trigger;
use crate::state::{CounterKind, ObjectMarks, State, Zone};
use crate::table::{Capability, GameTable};
use crate::zones::counters;

/// Untaps the active player's permanents
/// ([CR 502.3](https://yawgatog.com/resources/magic-rules/#R5023)): "the active player
/// determines which permanents they control will untap. Then they untap them all
/// simultaneously." Their events are kept as one group. The rule also says "effects can
/// keep one or more of a player's permanents from untapping". Where a permanent has the active
/// player choose the one card type they untap, that is asked first ([`untap_type`]). Where they
/// have a permanent they may choose not to untap, that choice is next ([`untap_choice`]), and then, where a rule lets them untap only some of their permanents,
/// which those are ([`untap_limit`]). The untaps wait for the answers: returns whether they do.
///
/// Where teams share their turns, each active player is asked in seat order, and the permanents of
/// them all untap at once.
pub(super) fn untap<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<bool, Full> {
    phasing::untap_step(s, t, sink)?;
    // Which permanents an effect keeps tapped is asked of their types as they are now.
    if t.can(Capability::SkipsUntap)
        && (s.active_players()).any(|player| !s.kept_tapped(player).is_empty())
    {
        layers::refresh(s, t, sink)?;
    }
    let first = s.active_players().in_seat_order().next();
    let first = first.unwrap_or(s.turn().active());
    let Some(kept) = untap_choice::ask_from(s, t, sink, first, Bitboard::EMPTY)? else {
        return Ok(true);
    };
    untap_permanents(s, t, sink, kept)?;
    Ok(false)
}

/// Untaps the active player's permanents together but those in `kept`, which the active
/// player chose to keep tapped or a limit keeps tapped, and those a rule or effect keeps tapped (see CR 502.3).
pub(super) fn untap_permanents<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    kept: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let others = if t.rules_of(RuleKind::UntapsInOthersStep).is_empty() {
        Bitboard::EMPTY
    } else {
        let others = untapping_with_the_active_player(s, t);
        if t.can(Capability::SkipsUntap) {
            others & !kept_of_any_player(s)
        } else {
            others
        }
    };
    // What "whenever you untap one or more permanents during your untap step" is asked about.
    let tapped = (t.listens_anywhere().hears(EventKind::UntappedInStep)).then(|| {
        (s.active_players().in_seat_order())
            .map(|player| (player, tapped(s, player)))
            .collect::<Vec<_>>()
    });
    sink.together();
    // Rebuilding a checkpoint can mark a permanent even if no card in the game
    // makes one skip an untap (see CR 502.3).
    let kept = kept | skip_marked_untaps(s);
    let untapped = if kept.is_empty()
        && t.rules_of(RuleKind::StaysTapped).is_empty()
        && !t.can(Capability::SkipsUntap)
        && !t.replaces_any().replaces(ReplacementKind::Untap)
    {
        untap_all::<L, false>(s, t, sink, Bitboard::EMPTY, false)
    } else {
        untap_restricted(s, t, sink, kept)
    };
    let untapped = untapped.and_then(|()| untap_others(s, t, sink, others));
    let untapped = untapped.and_then(|()| {
        if t.can(Capability::SkipsUntap) {
            return_as_untapped(s, t, sink)
        } else {
            Ok(())
        }
    });
    sink.apart();
    untapped?;
    if let Some(tapped) = tapped {
        layers::refresh(s, t, sink)?;
        for (player, tapped) in tapped {
            trigger::untapped_together(s, t, player, tapped)?;
        }
    }
    if <L::Multiplicity as vellum_kernel::stacks::TokenMultiplicity>::SUPPORTED
        && t.batches()
        && (s.has_stacks() || s.battlefield().len() > 32)
    {
        layers::refresh(s, t, sink)?;
        s.coalesce_tokens(|state, slot| {
            crate::zones::tokens::stack::merge_policy(t, &state.text_values(slot))
        });
    }
    Ok(())
}

/// Returns to their owners' hands the permanents of which an effect says "During your next untap
/// step, as you untap your permanents, return this land to its owner's hand" for the active
/// player. It is part of the turn-based action (see [CR 502.3]), which "doesn't use the stack", so
/// no player can respond. A permanent returns whether or not it could untap.
///
/// [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023
fn return_as_untapped<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    let mut returning = Bitboard::EMPTY;
    for player in s.active_players().in_seat_order() {
        returning |= s.take_returning_as_untaps(player);
    }
    // One that is phased out is treated as though it doesn't exist (see CR 702.26b).
    let returning = returning.filter(|slot| s.permanent_at(slot).is_some());
    if returning.is_empty() {
        return Ok(());
    }
    let entry = event::Entry::default();
    event::move_batch(
        s,
        t,
        sink,
        returning,
        Zone::Hand,
        event::Reason::Effect,
        entry,
    )
}

/// The tapped permanents of `player`, an active player, before anything untaps.
#[cold]
#[inline(never)]
fn tapped<L: Layout>(s: &State<L>, player: Seat) -> Bitboard<L::Slot> {
    let mut tapped = Bitboard::EMPTY;
    for &slot in s.battlefield() {
        if s.controller(slot) == player && s.object(slot).is_tapped() {
            tapped.insert(slot);
        }
    }
    tapped
}

/// The permanents of other players that untap in the active player's untap step, as "Untap this
/// artifact during each other player's untap step." says (see [CR 502.3]): "Then they untap them
/// all simultaneously." Found before anything untaps, with the active player's own. What keeps
/// a permanent tapped "during its controller's untap step" says nothing of this one. A player's
/// emblem may say it too, of the permanents they control.
///
/// [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023
#[cold]
#[inline(never)]
fn untapping_with_the_active_player<L: Layout>(s: &State<L>, t: &GameTable) -> Bitboard<L::Slot> {
    let active = s.active_players();
    let mut others = Bitboard::EMPTY;
    let mut said = |maker: Option<L::Slot>, id, you| {
        let Governed::UntapDuringUntapStepOf { objects, players } = t.rule(id).what else {
            unreachable!("a rule change of the kind that untaps in another player's untap step");
        };
        if !active.any(|player| s.is_for(&players, player, you)) {
            return;
        }
        if let Objects::All { filter, .. } = objects {
            let words = maker.map_or(Words::NONE, |maker| s.words_of(maker));
            for &slot in s.battlefield() {
                if filter.matches(s, t, slot, you, &words) {
                    others.insert(slot);
                }
            }
        } else if let Some(maker) = maker {
            others.insert(maker);
        }
    };
    rule_change::each_maker(s, t, RuleKind::UntapsInOthersStep, &mut said);
    others
}

/// Untaps the permanents [`untapping_with_the_active_player`] found, in the group of the active
/// player's own.
fn untap_others<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    others: Bitboard<L::Slot>,
) -> Result<(), Full> {
    if others.is_empty() {
        return Ok(());
    }
    let mut i = 0;
    while i < s.battlefield().len() {
        let slot = s.battlefield()[i];
        if others.contains(slot)
            && let Some(permanent) = s.permanent_at(slot)
        {
            event::untap(s, t, sink, permanent)?;
        }
        i += 1;
    }
    Ok(())
}

/// [`untap_all`] in a game where a rule or effect can keep a permanent tapped, or the active
/// player chose to keep some tapped (`kept`): a permanent's
/// own "doesn't untap during your untap step", an effect's "doesn't untap during its
/// controller's untap step for as long as ..." ([`locked_apart`]), or a mark from
/// "doesn't untap during its controller's next untap step" ([`skip_marked_untaps`]).
#[cold]
#[inline(never)]
fn untap_restricted<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    kept: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let mut skipped = kept;
    if t.can(Capability::SkipsUntap) {
        // An exerted permanent skips the untap step of the player who exerted it
        // (see CR 701.43a).
        skipped |= combat::attack_choices::skip_exerted_untaps(s);
        skipped |= skip_kept_untaps(s);
    }
    let stays_tapped = !t.rules_of(RuleKind::StaysTapped).is_empty();
    if stays_tapped {
        skipped |= locked_apart(s, t);
    }
    if !t.replaces_any().replaces(ReplacementKind::Untap) {
        return untap_all::<L, true>(s, t, sink, skipped, stays_tapped);
    }
    let emptied = emptied_instead(s, t, skipped, stays_tapped);
    for &(slot, ..) in &emptied {
        skipped.insert(slot);
    }
    let replaced = replaced_untaps(s, t, skipped, stays_tapped);
    for (slot, _) in &replaced {
        skipped.insert(*slot);
    }
    untap_all::<L, true>(s, t, sink, skipped, stays_tapped)?;
    for (slot, abilities) in replaced {
        untap_by_removing(s, t, sink, slot, &abilities)?;
    }
    for (slot, ability, kind) in emptied {
        crate::coverage::hit(ability);
        let (object, all) = (s.object_ref(slot), s.counters_of(slot, kind));
        let by = Some(s.controller(slot));
        counters::remove_from_object(&mut Game::new(s, t, sink), object, kind, all, by)?;
    }
    Ok(())
}

/// Whether the permanent in `slot` is one that the active player untaps in this step, and that
/// something other than a stun counter may stop: tapped, controlled by them, able to become untapped
/// and not among `skipped`.
/// One with a stun counter is not: its controller chooses which effect applies first (see CR 616.1),
/// and taking the stun counter off keeps the other counters.
fn would_untap<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    skipped: Bitboard<L::Slot>,
    stays_tapped: bool,
) -> bool {
    s.is_active(s.controller(slot))
        && s.object(slot).is_tapped()
        && !skipped.contains(slot)
        && s.counters_of(slot, CounterKind::Stun).is_zero()
        && !rule_change::cant_untap(s, t, slot)
        && !(stays_tapped && rule_change::static_untap_lock(s, t, slot))
}

/// The permanents that would untap and lose all of their counters of a kind instead, each with the
/// ability that says so ([`vellum_card::Replacement::loses_counters_instead_of_untapping`]). Found
/// before anything untaps, as the locks are, so a permanent that something else keeps tapped is not
/// among them. This applies before an ability of the permanent itself that removes a counter to
/// untap it, whose untap would only be replaced by this one: the controller chooses the order (see
/// CR 616.1), and the other one costs a counter for nothing.
fn emptied_instead<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    skipped: Bitboard<L::Slot>,
    stays_tapped: bool,
) -> Vec<(L::Slot, &'static Ability, CounterKind)> {
    (s.battlefield().iter())
        .filter(|&&slot| would_untap(s, t, slot, skipped, stays_tapped))
        .filter_map(|&slot| emptying(s, t, slot).map(|(ability, kind)| (slot, ability, kind)))
        .collect()
}

/// The first ability of a permanent on the battlefield that has the permanent in `slot` lose all of
/// its counters of a kind instead of untapping, with that kind.
fn emptying<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Option<(&'static Ability, CounterKind)> {
    let pick = |maker, _: &'static Ability, r: &'static Replacement| match *r {
        Replacement {
            replaces: Replaced::UntapsInUntapStep(permanents),
            rewrite: Rewrite::RemoveAllCountersInsteadOfUntapping(kind),
        } => permanents
            .matches(s, t, slot, s.controller(maker), &s.words_of(maker))
            .then_some(kind),
        _ => None,
    };
    replacement::replacements(s, t, ReplacementKind::Untap, pick)
        .next()
        .map(|(_, _, ability, kind)| (ability, kind))
}

/// The tapped permanents of the active player, but `skipped`, that would untap and have an
/// ability that replaces it, each with those abilities
/// ([`vellum_card::Replacement::untaps_by_removing`]): the ones it has now, those an Aura gives it
/// among them. Found before anything untaps, as the locks are.
fn replaced_untaps<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    skipped: Bitboard<L::Slot>,
    stays_tapped: bool,
) -> Vec<(L::Slot, Vec<&'static Ability>)> {
    (s.battlefield().iter())
        .filter(|&&slot| would_untap(s, t, slot, skipped, stays_tapped))
        .map(|&slot| (slot, replacing_untap(s, t, slot).collect::<Vec<_>>()))
        .filter(|(_, abilities)| !abilities.is_empty())
        .collect()
}

/// The abilities of the permanent in `slot` that remove a counter instead of untapping it in its
/// controller's untap step ([`Ability::removes_to_untap`]).
fn replacing_untap<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    slot: L::Slot,
) -> impl Iterator<Item = &'static Ability> + 'a {
    s.abilities(t, slot).filter_map(move |(ability, a)| {
        (a.removes_to_untap().is_some()
            && crate::interpret::static_condition_holds(s, t, slot, ability, a))
        .then_some(a)
    })
}

/// Whether the permanent in `slot` stays tapped in its controller's untap step because something
/// happens instead: it has an ability that untaps it only for a counter it lacks, or it would lose
/// counters.
#[inline]
pub(crate) fn stays_tapped_instead<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    t.replaces_any().replaces(ReplacementKind::Untap)
        && (replacing_untap(s, t, slot)
            .filter_map(Ability::removes_to_untap)
            .any(|kind| s.counters_of(slot, kind).is_zero())
            || emptying(s, t, slot).is_some())
}

/// "Remove a [kind] counter from it instead. If you do, untap it." of the permanent in `slot`, for
/// each of `abilities` in turn: the untap that follows one removal is an event that the next ability
/// replaces again (see [CR 614.5]): "A replacement effect doesn't invoke itself repeatedly; it
/// gets only one opportunity to affect an event or any modified events that may replace that
/// event." Without the counter it stays tapped.
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
fn untap_by_removing<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    abilities: &[&'static Ability],
) -> Result<(), Full> {
    for &ability in abilities {
        crate::coverage::hit(ability);
        let Some(kind) = ability.removes_to_untap() else {
            continue;
        };
        if s.counters_of(slot, kind).is_zero() {
            return Ok(());
        }
        let source = s.object_ref(slot);
        let by = Some(s.controller(slot));
        counters::remove_from_object(&mut Game::new(s, t, sink), source, kind, L::Count::ONE, by)?;
    }
    match s.permanent_at(slot) {
        Some(permanent) => event::untap(s, t, sink, permanent),
        None => Ok(()),
    }
}

/// The active player's permanents that an effect or another permanent keeps tapped in this untap
/// step, as "That creature doesn't untap during its controller's untap step for as long as ..."
/// and "Islands don't untap during their controllers' untap steps." do ([CR 502.3]): "Then they
/// untap them all simultaneously." So the set is found before anything untaps: a lock whose
/// source untaps in this same step still keeps its permanent tapped in it, and ends at the next
/// state-based check.
///
/// [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023
fn locked_apart<L: Layout>(s: &State<L>, t: &GameTable) -> Bitboard<L::Slot> {
    let mut locked = Bitboard::EMPTY;
    for &slot in s.battlefield() {
        if s.is_active(s.controller(slot))
            && s.object(slot).is_tapped()
            && rule_change::untap_lock_apart(s, t, slot)
        {
            locked.insert(slot);
        }
    }
    locked
}

/// The active player's permanents that the effect "doesn't untap during its controller's
/// next untap step" keeps tapped in this one ([CR 502.3]): "Normally, all of a player's
/// permanents untap, but effects can keep one or more of a player's permanents from
/// untapping." The mark is read in the untap step of whoever controls the permanent then,
/// and this step clears it on each of them, tapped or not, so a permanent that was untapped
/// already untaps normally the step after. One that an effect keeps tapped for two untap steps
/// keeps the mark for the second ([`State::use_up_untap_skip`]). The untap is not replaced, it does not happen, so
/// a stun counter on a marked permanent stays.
///
/// [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023
fn skip_marked_untaps<L: Layout>(s: &mut State<L>) -> Bitboard<L::Slot> {
    let marked = s.marked(ObjectMarks::SKIPS_NEXT_UNTAP);
    if marked.is_empty() {
        return Bitboard::EMPTY;
    }
    let mut skipped = Bitboard::EMPTY;
    let mut i = 0;
    while i < s.battlefield().len() {
        let slot = s.battlefield()[i];
        if marked.contains(slot)
            && s.is_active(s.controller(slot))
            && s.permanent_at(slot).is_some()
        {
            s.use_up_untap_skip(slot);
            if s.object(slot).is_tapped() {
                skipped.insert(slot);
            }
        }
        i += 1;
    }
    skipped
}

/// The active player's permanents that "artifacts and creatures target opponent controls don't
/// untap during that player's next untap step" keeps tapped in this one
/// ([CR 502.3](https://yawgatog.com/resources/magic-rules/#R5023)): "effects can keep one or
/// more of a player's permanents from untapping." The effect is on the player, so it reaches
/// whatever they control now, of the types they have now. This step uses up every such effect.
/// Called only in a game with [`Capability::SkipsUntap`].
fn skip_kept_untaps<L: Layout>(s: &mut State<L>) -> Bitboard<L::Slot> {
    let mut kept = Bitboard::EMPTY;
    for player in s.active_players().in_seat_order() {
        kept |= kept_untaps(s, player);
        s.use_up_kept_tapped(player);
    }
    kept
}

/// The permanents of `player`, an active player, that effects keep tapped through this untap step, by their
/// types ([`State::kept_tapped`]) or by name ([`State::named_kept_tapped`]).
pub(super) fn kept_untaps<L: Layout>(s: &State<L>, player: Seat) -> Bitboard<L::Slot> {
    let types = s.kept_tapped(player);
    let named = s.named_kept_tapped(player);
    let mut kept = Bitboard::EMPTY;
    if types.is_empty() && named.is_empty() {
        return kept;
    }
    for &slot in s.battlefield() {
        if s.controller(slot) == player
            && (named.contains(slot) || s.derived(slot).types.intersects(types))
        {
            kept.insert(slot);
        }
    }
    kept
}

/// The permanents that "creatures don't untap during target player's next untap step" keeps tapped
/// in this one, whoever controls them ([`State::all_kept_tapped`], see CR 502.3).
#[cold]
#[inline(never)]
fn kept_of_any_player<L: Layout>(s: &State<L>) -> Bitboard<L::Slot> {
    let types = (s.active_players().in_seat_order()).fold(Types::NONE, |all, player| {
        all.union(s.all_kept_tapped(player))
    });
    let mut kept = Bitboard::EMPTY;
    if !types.is_empty() {
        for &slot in s.battlefield() {
            if s.derived(slot).types.intersects(types) {
                kept.insert(slot);
            }
        }
    }
    kept
}

/// [`untap`], inside the group it opens. With `RESTRICTED`, the permanents in `skipped` stay
/// tapped, and with `stays_tapped` so do those whose own rule says they don't untap.
#[inline]
fn untap_all<L: Layout, const RESTRICTED: bool>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    skipped: Bitboard<L::Slot>,
    stays_tapped: bool,
) -> Result<(), Full> {
    let mut i = 0;
    while i < s.battlefield().len() {
        let slot = s.battlefield()[i];
        if s.is_active(s.controller(slot))
            && let Some(permanent) = s.permanent_at(slot)
            && (!RESTRICTED
                || !(skipped.contains(slot)
                    || stays_tapped && rule_change::static_untap_lock(s, t, slot)))
        {
            event::untap(s, t, sink, permanent)?;
        }
        i += 1;
    }
    Ok(())
}
