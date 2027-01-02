//! Each move of a batch as replacement effects and attachment choices leave it, decided before
//! any object of the batch moves ([`prepare_move`]), and in turn order when the players choose
//! as their permanents enter or as they discard cards ([`prepare_entries`]).
//!
//! Implements: CR 400.6

use vellum_kernel::Attachment;
use vellum_kernel::Number as _;
use vellum_kernel::reference::Exile;
use vellum_kernel::stacks::TokenMultiplicity as _;

use super::{Entry, PreparedMove};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::replacement::{self, event::Sink};
use crate::state::{RuleKind, State, Zone};
use crate::table::{Capability, GameTable};
use crate::zone::Place;

/// Before entry replacement effects run on a batch moving face up to the battlefield, every
/// player who will be able to look at those objects on the battlefield looks at them
/// ([CR 400.6]): "If the object is moving to the battlefield, each other player who will be
/// able to look at it in that zone does so. Then any appropriate replacement effects, whether
/// they come from that object or from elsewhere, are applied to that event."
///
/// [CR 400.6]: https://yawgatog.com/resources/magic-rules/#R4006
#[inline]
pub(super) fn reveal_entering<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    ordered: &[L::Slot],
    entry: Entry<L>,
) {
    if entry.face.is_face_down() {
        return;
    }
    for &slot in ordered {
        let object = s.object(slot);
        let from = object.zone();
        if from == Zone::Nowhere
            || object.is_token()
            || (from.is_public() && !object.face().is_face_down() && !s.in_attraction_deck(slot))
        {
            continue;
        }
        if crate::continuous::rule_change::prohibits_entry_move(
            s,
            t,
            slot,
            from,
            entry.controller,
            entry.face,
        ) {
            continue;
        }
        s.show_to_all(sink, slot);
    }
}

/// Applies the replacements and attachment choices for one move before the batch moves.
/// For an Aura that enters without a specified attachment, "that player chooses what it will
/// enchant as the Aura enters the battlefield" (see [CR 303.4f]). If nothing is legal to enchant,
/// "the Aura remains in its current zone, unless that zone is the stack" (see [CR 303.4g]).
///
/// [CR 303.4f]: https://yawgatog.com/resources/magic-rules/#R3034f
/// [CR 303.4g]: https://yawgatog.com/resources/magic-rules/#R3034g
#[inline]
#[allow(clippy::too_many_arguments)]
pub(super) fn prepare_move<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut m: replacement::Move<L>,
    batch: &[L::Slot],
    auras: bool,
    shuffled: &mut Option<Bitboard<L::Slot>>,
    [topped, bottomed]: [&mut Option<Bitboard<L::Slot>>; 2],
) -> Result<Option<PreparedMove<L>>, Full> {
    let replacement::Move { slot, from, to, .. } = m;
    // see CR 111.8: "A token that has left the battlefield can't move to another zone or
    // come back onto the battlefield. If such a token would change zones, it remains in
    // its current zone instead." A token on the stack is a copy of a spell, which leaves
    // it as a spell does: onto the battlefield as a token as it resolves
    // (see [CR 608.3f](https://yawgatog.com/resources/magic-rules/#R6083f)), or to where a
    // card would go, where the state-based check ends it (see CR 704.5e). A copy of a card
    // never was on the battlefield, and only a cast of it moves it onto the stack
    // (see CR 707.12).
    if s.object(slot).is_token()
        && !matches!(from, Zone::Battlefield | Zone::Nowhere | Zone::Stack)
        && to != Zone::Stack
        && !(from == Zone::Exile && s.prepare_source(slot).is_some())
    {
        return Ok(None);
    }
    if to == Zone::Battlefield
        && crate::continuous::rule_change::prohibits_entry_move(
            s,
            t,
            slot,
            from,
            m.entry.controller,
            m.entry.face,
        )
    {
        // A spell can't stay on the stack once it has resolved, so it goes where an Aura spell with
        // nothing to enchant goes (see CR 303.4g).
        if from != Zone::Stack {
            return Ok(None);
        }
        m.to = Zone::Graveyard;
        m.entry = Entry::default();
    }
    // An Aura with nothing legal to enchant stays where it is (see CR 303.4g), so it never
    // enters, and its controller makes none of the choices it would make as it enters (see
    // CR 614.12): no copy, color or cost to enter is chosen. Only an Aura's own face is read
    // here; one that becomes an Aura by copying is caught after its copy is chosen, below.
    if auras
        && to == Zone::Battlefield
        && from != Zone::Stack
        && m.entry.attach.is_none()
        && replacement::has_nothing_to_enchant(s, t, sink, slot, m.entry)?
    {
        stay(s, slot);
        return Ok(None);
    }
    replacement::moving(s, t, sink, &mut m, batch)?;
    if m.to == Zone::Battlefield && t.can(Capability::SacrificesNamesakes) {
        replacement::sacrificing_first(s, t, sink, m)?;
    }
    if m.to == Zone::Battlefield && !m.entry.cost_paid && t.can(Capability::ChoosesAsEnters) {
        if !t.rules_of(RuleKind::CantEnterFromZone).is_empty() && copies_prohibited(s, t, sink, m)?
        {
            return copy_cant_enter(s, t, sink, m);
        }
        let Some(mut paid) = replacement::paying_to_enter(s, t, sink, m, batch)? else {
            return Ok(None);
        };
        if paid.to == Zone::Battlefield && !paid.entry.x.is_zero() {
            paid = replacement::with_chosen_counters(s, t, sink, paid)?;
        }
        m = replacement::for_each(s, t, sink, paid, batch)?;
        m = replacement::adding_counter(s, t, sink, m)?;
        m = replacement::tribute(s, t, sink, m)?;
    } else if m.to == Zone::Battlefield
        && t.can(Capability::ChoosesAsEnters)
        && (t.can(Capability::GrantsEntryChoice)
            || replacement::selected_copy(sink, slot).is_some())
    {
        // A land being played was asked about these before it moved, and they apply to it now. It
        // has none of its own: it gets one only as a copy, or where a card grants it.
        m = replacement::adding_counter(s, t, sink, m)?;
    }
    // After every choice that adds a counter, so each replacement of counters sees the sum.
    if m.to == Zone::Battlefield {
        replacement::settle_entering_counters(s, t, sink, &mut m)?;
    }
    // An Aura token created attached to an object it may not enchant is not created
    // (see CR 303.4i).
    if auras
        && m.to == Zone::Battlefield
        && m.from == Zone::Nowhere
        && let Some(Attachment::Object(host)) = m.entry.attach
        && !replacement::may_enter_enchanting(s, t, sink, slot, m.entry, host)?
    {
        return Ok(None);
    }
    if auras
        && m.to == Zone::Battlefield
        && m.from != Zone::Nowhere
        && !check_copied_attach(s, t, sink, &mut m)?
    {
        return Ok(None);
    }
    if auras && m.to == Zone::Battlefield && m.entry.attach.is_none() {
        match replacement::enchants(s, t, sink, slot, m.entry)? {
            replacement::Enchants::NotAnAura => {}
            replacement::Enchants::Host(Attachment::Object(host)) => {
                m.entry.attach = Some(Attachment::Object(host));
            }
            replacement::Enchants::Host(host) => m.entry.attach = Some(host),
            replacement::Enchants::Nothing => {
                // The Aura does not enter, so what it chose as it would have entered is
                // forgotten, as for a cost to enter that was not paid.
                forget_entry_choices(sink, slot);
                if from != Zone::Stack {
                    stay(s, slot);
                    return Ok(None);
                }
                m.to = Zone::Graveyard;
            }
        }
    }
    if m.shuffle && m.to == Zone::Library {
        shuffled.get_or_insert(Bitboard::EMPTY).insert(m.slot);
    }
    if m.end == Some(Place::Top) && m.to == Zone::Library {
        topped.get_or_insert(Bitboard::EMPTY).insert(m.slot);
    }
    if m.end == Some(Place::Bottom) && m.to == Zone::Library {
        bottomed.get_or_insert(Bitboard::EMPTY).insert(m.slot);
    }
    let mult = L::Multiplicity::of(s.multiplicity(m.slot)).unwrap_or(L::Multiplicity::ONE);
    Ok(Some((m.slot, m.from, m.to, m.entry, mult)))
}

/// Whether `m` would enter as a copy of what can't enter the battlefield.
#[cold]
#[inline(never)]
fn copies_prohibited<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &Sink<L>,
    m: replacement::Move<L>,
) -> Result<bool, Full> {
    let Some(copied) = replacement::selected_copy(sink, m.slot) else {
        return Ok(false);
    };
    crate::continuous::rule_change::prohibits_copy(s, t, m.slot, m.entry, copied)
}

/// Leaves `m` out, a permanent that would enter as a copy of what can't enter, as a land is (see CR
/// 614.12). A spell goes to its owner's graveyard, and anything else stays where it is.
#[cold]
#[inline(never)]
fn copy_cant_enter<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    m: replacement::Move<L>,
) -> Result<Option<PreparedMove<L>>, Full> {
    let (slot, spell) = (m.slot, m.from == Zone::Stack);
    let Some(gone) = replacement::declined(s, t, sink, m)?.filter(|_| spell) else {
        return Ok(None);
    };
    let mult = L::Multiplicity::of(s.multiplicity(slot)).unwrap_or(L::Multiplicity::ONE);
    Ok(Some((slot, gone.from, gone.to, gone.entry, mult)))
}

/// Leaves an Aura with nothing to enchant where it is (see CR 303.4g). A card exiled until
/// something leaves the battlefield and kept in exile this way is no longer linked to it.
fn stay<L: Layout>(s: &mut State<L>, slot: L::Slot) {
    if let Some(card) = s.card_in(s.object_ref(slot), Exile) {
        s.end_exiled_until(card);
    }
}

fn forget_entry_choices<L: Layout>(sink: &mut Sink<L>, slot: L::Slot) {
    sink.chosen.retain(|&(p, _)| p != slot);
    sink.copies.retain(|copy| copy.copier != slot);
    sink.copied_counters.retain(|&(by, ..)| by != slot);
    sink.exiled.retain(|&(by, _)| by != slot);
    sink.chosen_secretly.retain(|&(by, ..)| by != slot);
    sink.chosen_permanents.retain(|&(by, _)| by != slot);
    sink.emblems.retain(|&(by, ..)| by != slot);
}

/// Checks a card that entered as a copy (or declined to copy when it was not printed as an Aura
/// or Equipment) against the host the effect named once the copy is known. Returns `false` if an
/// Aura can't enchant that host and stays where it is (see CR 303.4i); clears `attach` for a
/// non-Aura so it enters unattached.
fn check_copied_attach<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    m: &mut replacement::Move<L>,
) -> Result<bool, Full> {
    let Some(host) = m.entry.attach else {
        return Ok(true);
    };
    if replacement::selected_copy(sink, m.slot).is_none()
        && replacement::printed_attaches(s, t, m.slot, m.entry)
    {
        return Ok(true);
    }
    let (attaches, allowed) =
        replacement::may_enter_attached_to(s, t, sink, m.slot, m.entry, Some(host))?;
    if allowed {
        return Ok(true);
    }
    if attaches == replacement::Attaches::Aura {
        forget_entry_choices(sink, m.slot);
        if m.from != Zone::Stack {
            stay(s, m.slot);
            return Ok(false);
        }
        m.to = Zone::Graveyard;
    }
    m.entry.attach = None;
    Ok(true)
}

/// When each permanent enters under its owner's control, or each card is discarded by its owner or
/// each permanent of its controller is put into a graveyard, in a game with a card that may change
/// where it goes, prepare the moves by those players
/// in turn order (see [CR 101.4]): "the active player (the player whose turn it is) makes any
/// choices required, then the next player in turn order ... makes any choices required".
/// "Then the actions happen simultaneously." Keep the prepared moves in their original order
/// so committing the batch still reports the events in game order.
///
/// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
#[cold]
#[inline(never)]
pub(super) fn prepare_entries<L: Layout, const N: usize>(
    s: &mut State<L>,
    ordered: &[L::Slot],
    moves: &mut L::Queue<PreparedMove<L>, N>,
    mut prepare: impl FnMut(&mut State<L>, L::Slot) -> Result<Option<PreparedMove<L>>, Full>,
) -> Result<(), Full> {
    let mut prepared: L::Queue<Option<PreparedMove<L>>, N> = Default::default();
    for _ in ordered {
        prepared.push(None)?;
    }
    for player in s.players_in_turn_order(s.players()) {
        for (&slot, result) in ordered.iter().zip(prepared.as_mut_slice()) {
            if s.controller_or_owner(slot) == Some(player) {
                *result = prepare(s, slot)?;
            }
        }
    }
    for &m in prepared.iter().flatten() {
        moves.push(m)?;
    }
    Ok(())
}
