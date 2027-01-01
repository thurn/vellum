//! The permission that has a card cost more to cast, or gives the spell affinity, and what else
//! lets the player cast the card without that increase.
//!
//! Implements: none. Reads the permissions its parent module grants.

use vellum_card::{Face, FaceIx, PermitStatus};

use super::super::{exiled, graveyard, legal};
use super::particular::begins;
use super::permission;
use crate::continuous::rule_change;
use crate::ids::Seat;
use crate::keywords::flashback;
use crate::layout::Layout;
use crate::state::{Permitted, State, Zone};
use crate::table::{Capability, GameTable};

/// [`super::permission`] where the one found, `dear`, has the spell cost more to cast. The player
/// chooses which of several permissions they use (see [CR 601.3]), and would use one without the
/// increase: another effect's on the card, the flashback a static ability gives it, or what lets
/// them cast it from their graveyard for its own costs, for which this gives None, as for a card
/// with no permission on it. With none of these it is the one with the least increase. Out of line:
/// only a card that an effect made dearer comes here.
///
/// A permission to cast the card for life, or to cast a few cards for nothing
/// ([`super::limited_free`]), is not taken in place of `dear`, since it would no longer let the
/// player pay the card's mana cost.
///
/// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
#[cold]
#[inline(never)]
pub(super) fn avoided<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
    dear: Permitted<L>,
) -> Option<Permitted<L>> {
    let cheaper = (s.cast_permissions())
        .filter(|p| {
            let limited = p.terms.limit().is_some();
            p.terms.increase < dear.terms.increase
                && !p.terms.is_for_life()
                && !(limited && p.terms.is_free())
                && begins(s, t, player, slot, face, p)
                && !exiled::prefers_printed(s, t, slot, face, p.terms)
        })
        .min_by_key(|p| (p.terms.increase, p.terms.limit().is_some()));
    if cheaper.is_some_and(|p| p.terms.increase == 0) {
        return cheaper;
    }
    if s.reaches_elsewhere()
        && let Some(granted) = flashback::granted(s, t, player, slot, face)
    {
        return Some(granted);
    }
    if castable_from_graveyard_as_is(s, t, player, slot, face) {
        return None;
    }
    cheaper.or(Some(dear))
}

/// Whether a rule change, a permanent or the card itself lets `player` cast the card in `slot` from a
/// graveyard as `face` for no more than its own costs. It must accept the spell with any X, because
/// the permission is chosen before X is, and the other permission would allow every X.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn castable_from_graveyard_as_is<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> bool {
    if s.object(slot).zone() != Zone::Graveyard || face.is_face_down() {
        return false;
    }
    if rule_change::plays_as_held(s, t, player, slot)
        && legal::use_self_graveyard_permission(s, t, player, slot, face)
    {
        return true;
    }
    let cast_face = s.copiable(slot).turned(t, face).face(t);
    t.can(Capability::CastsFromGraveyard)
        && [0, u8::MAX]
            .into_iter()
            .all(|x| graveyard::permits_as_is(s, t, player, slot, cast_face, x))
}

/// The card whose permission has `player` pay more to cast `face` of the card in `slot`, still where
/// it is, if one does ([`vellum_kernel::state::Permission::increase`]). Out of line: only a cast that
/// an increase applies to comes here, in a game where a target changes what a spell costs.
#[cold]
#[inline(never)]
pub(crate) fn increased_by_permission<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> Option<L::Card> {
    permission_for(s, t, player, slot, face)
        .filter(|p| p.terms.increase > 0)
        .map(|p| p.source)
}

/// The card whose permission gives affinity to the spell that `player` would cast `face` of the card
/// in `slot` as, still where it is, if one does ([`PermitStatus::WithAffinity`]). No face is read
/// unless the card has such a permission.
#[inline]
pub(crate) fn affinity_by_permission<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> Option<L::Card> {
    let gives = |p: &Permitted<L>| p.terms.status == PermitStatus::WithAffinity;
    if !s
        .cast_permissions()
        .any(|p| p.card.slot == slot && gives(&p))
    {
        return None;
    }
    permission_for(s, t, player, slot, face)
        .filter(gives)
        .map(|p| p.source)
}

/// The permission under which `player` would cast `face` of the card in `slot`, if one lets them.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "finds which of the card's faces is the one being cast"
)]
fn permission_for<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> Option<Permitted<L>> {
    let ix = (s.card_def(t, slot)?.face_ixs())
        .find(|&ix| std::ptr::eq(s.copiable(slot).turned(t, ix).face(t), face))?;
    permission(s, t, player, slot, ix)
}
