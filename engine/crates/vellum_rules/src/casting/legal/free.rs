//! The casts a rule change in force, or the permission for the card, allows without paying a mana
//! cost.
//!
//! Implements: none. The parent module declares these rules.

use crate::card::{Castings, Face, FaceIx};
use crate::continuous::rule_change;
use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Free, Permitted, State, Zone};
use crate::table::{Capability, GameTable};

use super::super::costs::{From, option_sets};
use super::super::{exiled, start};
use super::ways::{self, Ways};
use super::{Situation, costs_life, given_conspire, library_top, refused};

/// Appends the casts of `face` without paying its mana cost that a rule change in force or its
/// permission allows ([`Castings::FREE`]), with any of the face's additional costs and none of its
/// alternative costs (see [CR 118.9a]): "Only one alternative cost can be applied to any one spell
/// as it's being cast." What a permission asks beside the other costs is paid with it, where a rule
/// change gives the free cost: that of another permission is only for casts under it. A cost increase is still paid, and X is 0 (see CR 107.3b). Out of
/// line: only a game with such a rule in force comes here.
///
/// [CR 118.9a]: https://yawgatog.com/resources/magic-rules/#R1189a
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(super) fn free_options<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face: FaceIx,
    ways: Ways,
    from: From,
    in_own_hand: &dyn Fn() -> bool,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    if ways.added.any() {
        free_with_added(s, t, now, slot, face, ways, out)?;
    }
    if !ways.may_be_free() {
        return Ok(());
    }
    // A resolving effect that lets the card be cast is another permission, which asks no life.
    if !matches!(from, From::Resolution { .. })
        && super::super::life_for_mana::may_replace_mana(t)
        && costs_life(s, t, now.player, slot, face)
    {
        return library_top::life_options(s, t, now, slot, face, ways, out);
    }
    // Until a permanent such as Omniscience is on the battlefield, nothing frees any card. Seeing
    // that before the face is read saved the rollout benchmark 0.14%.
    let permission = any_permission(s, t, slot, from);
    if !permission && !ways::any_free_rule(s, t, now.player) {
        return Ok(());
    }
    let def_face = s.copiable(slot).turned(t, face).face(t);
    let free = ways::free_by_rule(s, t, now.player, slot, def_face)
        || permission && free_by_permission(s, t, now.player, slot, face, def_face, from);
    if !free {
        return Ok(());
    }
    let from = from.without_paying();
    for costs in option_sets::<false>(def_face, true, in_own_hand, |_| false) {
        let costs = costs.with_free();
        if ways.permitted(s, t, now.player, slot, def_face, costs)
            && refused(s, t, now, slot, face, costs, from, ways.increase).is_none()
        {
            given_conspire::push(s, t, now, slot, face, costs, from, ways.increase, out)?;
        }
    }
    Ok(())
}

/// Appends the casts of `face` that a rule change frees of its mana cost and that pay what a
/// permission asks for beside it ([`Ways::added`]). Out of line: few permissions ask for more.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn free_with_added<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face: FaceIx,
    ways: Ways,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let def_face = s.copiable(slot).turned(t, face).face(t);
    if !ways::free_by_rule(s, t, now.player, slot, def_face) {
        return Ok(());
    }
    let from = From::Priority.without_paying();
    let grants = t.keyed_grants();
    for costs in (ways.added).casts_paying(def_face, grants, &Castings::with_free) {
        if refused(s, t, now, slot, face, costs, from, 0).is_none() {
            given_conspire::push(s, t, now, slot, face, costs, from, 0, out)?;
        }
    }
    Ok(())
}

/// Appends the casts of `face` that a resolving effect lets its controller pay for by discarding
/// a card rather than paying the mana cost ([`Castings::with_discard_instead`]), with any of the
/// face's additional costs. Out of line: only such an effect comes here.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    clippy::too_many_arguments,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(super) fn discard_options<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face: FaceIx,
    from: From,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let def_face = s.copiable(slot).turned(t, face).face(t);
    for costs in option_sets::<false>(def_face, true, || false, |_| false) {
        let costs = costs.with_discard_instead();
        if refused(s, t, now, slot, face, costs, from, 0).is_none() {
            given_conspire::push(s, t, now, slot, face, costs, from, 0, out)?;
        }
    }
    Ok(())
}

/// Whether a permission lets `player` cast the card in `slot` as its face `ix`, which is `face`,
/// without paying its mana cost, as well as for it (see [CR 118.9]): "An alternative cost is a
/// cost listed in a spell's text, or applied to it from another effect, that its controller may
/// pay rather than paying the spell's mana cost." Nahiri, Forged in Fury's "You may cast
/// Equipment spells this way without paying their mana costs." "This way" is by the permission,
/// so an effect that offers the cast as it resolves reads none ([`From::Resolution`]). The
/// permission may be that of the permanent that exiled the card ([`exiled::gives_free`]).
///
/// [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
#[cold]
#[inline(never)]
pub(super) fn free_by_permission<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ix: FaceIx,
    face: &Face,
    from: From,
) -> bool {
    from == From::Priority
        && (free_by_effect(s, t, player, slot, ix, face)
            || start::limited_free(s, t, player, slot, ix).is_some()
            || t.can(Capability::CastsExiled) && exiled::gives_free(s, t, player, slot, face))
}

/// Whether there is any permission for [`free_by_permission`] to read for the card in `slot`,
/// whoever has it and whatever it allows.
#[inline]
fn any_permission<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, from: From) -> bool {
    from == From::Priority
        && (s.cast_permissions().next().is_some()
            || t.can(Capability::CastsExiled) && s.object(slot).zone() == Zone::Exile)
}

/// [`free_by_permission`] of the permissions that effects started.
fn free_by_effect<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ix: FaceIx,
    face: &Face,
) -> bool {
    s.cast_permissions().any(|p| {
        p.terms.free == Free::Some
            && p.card.slot == slot
            && p.terms.player == player
            && crate::casting::allows_face(s, t, &p.terms, slot, ix)
            && p.terms.available_on(s.turn())
            && start::permission_met(s, t, &p)
            && (t.def(p.source).permit_free_for())
                .is_some_and(|&spells| {
                rule_change::accepts_cast(s, t, player, slot, spells, face, 0)
            })
    })
}

/// Whether the free cast that `player` begins of the card in `slot`, still in exile, as its face
/// `face` relies on the permission of the permanent that exiled it for one card each turn, so that
/// it uses that up ([`exiled::use_once`]): no effect lets the card be cast for its costs while an
/// effect or a rule change makes that cast free.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(in crate::casting) fn relies_on_exiler<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> bool {
    let def_face = s.copiable(slot).turned(t, face).face(t);
    let castable = start::permission(s, t, player, slot, face).is_some()
        || exiled::permits(s, t, player, slot, def_face, Castings::NONE);
    let free = ways::free_by_rule(s, t, player, slot, def_face)
        || free_by_effect(s, t, player, slot, face, def_face)
        || start::limited_free(s, t, player, slot, face).is_some();
    exiled::gives_free(s, t, player, slot, def_face) && !(castable && free)
}

/// The permission that a free cast of the card in `slot` as `face` is by, where `found` lets
/// `player` cast it for its costs: the one for a few free casts ([`start::limited_free`]), which the
/// cast then uses up, unless something with no such limit makes it free.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(in crate::casting) fn permission_of_free_cast<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
    found: Permitted<L>,
) -> Permitted<L> {
    let def_face = s.copiable(slot).turned(t, face).face(t);
    if found.terms.waives_mana_cost()
        || found.terms.is_for_life()
        || ways::free_by_rule(s, t, player, slot, def_face)
        || free_by_effect(s, t, player, slot, face, def_face)
    {
        return found;
    }
    start::limited_free(s, t, player, slot, face).unwrap_or(found)
}
