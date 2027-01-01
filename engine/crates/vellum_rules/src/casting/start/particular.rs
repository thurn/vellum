//! Which of several permissions lets a player cast one card, where the first found is not the
//! answer.
//!
//! Implements: none. The start module declares the rules of casting permissions (CR 601.3).

use vellum_card::{FaceIx, PermitStatus};

use super::super::permit::allows_face;
use super::permission_met;
use crate::casting::timing;
use crate::continuous::rule_change;
use crate::ids::Seat;
use crate::keywords::flashback;
use crate::layout::Layout;
use crate::state::{Permitted, State};
use crate::table::GameTable;

/// [`super::permission`] where the first permission found is a plotted card's, which lets its
/// player cast it only at sorcery speed (see [CR 702.170d]): "A plotted card's owner may
/// cast it from exile without paying its mana cost during their main phase while the stack
/// is empty during any turn after the turn in which it became plotted." Or where it is for
/// harmonize, which is a way to cast the card of its own ([`super::harmonized`]) and no permission to
/// cast it otherwise. So is flashback for a cost with colored mana ([`flashback::numbers`]). Or
/// where it is flashback for mana, and a later effect may have given the card
/// flashback {0}: a card with both is cast for nothing. Flashback for the mana cost of a face that has
/// none permits nothing ([`flashback::has_cost`]). Out of line: only a game with such a card
/// comes here.
///
/// [CR 702.170d]: https://yawgatog.com/resources/magic-rules/#R702170d
#[cold]
#[inline(never)]
pub(super) fn particular_permission<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> Option<Permitted<L>> {
    let mut permitted = (s.cast_permissions()).filter(|p| begins(s, t, player, slot, face, p));
    let first = permitted.next();
    let found = (first.filter(|p| p.terms.is_flashback() && !p.terms.is_free()))
        .and_then(|_| permitted.find(|p| p.terms.is_flashback() && p.terms.is_free()))
        .or(first);
    if found.is_none() && s.reaches_elsewhere() {
        return flashback::granted(s, t, player, slot, face);
    }
    found
}

/// Whether `player` may begin to cast the card in `slot` as `face` under the permission `p` now,
/// for what that permission or the card itself costs. Not of harmonize, nor of flashback for a cost
/// with colored mana, which are ways to cast the card of their own.
pub(super) fn begins<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
    p: &Permitted<L>,
) -> bool {
    p.card.slot == slot
        && rule_change::may_use(s, t, player, p)
        && allows_face(s, t, &p.terms, slot, face)
        && p.terms
            .available(s.turn(), || timing::sorcery_timing(s, player))
        && !matches!(
            p.terms.status,
            PermitStatus::Harmonized | PermitStatus::FlashbackFor(_)
        )
        && permission_met(s, t, p)
        && flashback::has_cost(s, t, slot, face, p.terms)
}

/// Whether an effect gave the card in `slot` harmonize for `player`, its cost the card's mana
/// cost ([`PermitStatus::Harmonized`]). One pass over no entries where no permission lasts.
#[inline]
pub(crate) fn harmonized<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> bool {
    s.cast_permissions().any(|p| {
        p.card.slot == slot
            && rule_change::may_use(s, t, player, &p)
            && p.terms.status == PermitStatus::Harmonized
    })
}
