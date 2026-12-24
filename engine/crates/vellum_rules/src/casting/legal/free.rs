//! The casts a rule change in force allows without paying a mana cost.
//!
//! Implements: none. The parent module declares these rules.

use crate::bitboard::Bitboard;
use crate::card::FaceIx;
use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::state::State;
use crate::table::{Capability, GameTable};

use super::super::costs::{From, option_sets};
use super::cast_condition::cast_condition_holds;
use super::ways::{self, Ways};
use super::{Situation, copies, costs_life, library_top, refused};

/// Appends the casts of `face` without paying its mana cost that a rule change in force
/// allows ([`Castings::FREE`]), with any of the face's additional costs and none of its
/// alternative costs (see [CR 118.9a]): "Only one alternative cost can be applied to any one spell
/// as it's being cast." A cost increase is still paid, and X is 0 (see CR 107.3b). Out of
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
    if t.can(Capability::LibraryTop) && costs_life(s, t, now.player, slot, face) {
        return library_top::life_options(s, t, now, slot, face, ways, out);
    }
    let def_face = s.copiable(slot).turned(t, face).face(t);
    if !ways::free_by_rule(s, t, now.player, slot, def_face) {
        return Ok(());
    }
    let from = from.without_paying();
    for costs in option_sets::<false>(def_face, true, in_own_hand, |_| false) {
        let costs = costs.with_free();
        if ways.permitted(s, t, now.player, slot, def_face, costs)
            && refused(s, t, now, slot, face, costs, from, ways.increase).is_none()
        {
            out.push(Opt::Cast { slot, face, costs })?;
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
            out.push(Opt::Cast { slot, face, costs })?;
        }
    }
    Ok(())
}

/// Retains candidates whose timing is legal through a free alternative cost.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads each face the card may be cast as"
)]
pub(super) fn free_at_instant_speed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cards: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    cards.filter(|slot| {
        copies::castable_def(s, t, slot, From::Priority).is_some_and(|def| {
            def.face_ixs().any(|f| {
                let face = def.face(f);
                face.playable()
                    && cast_condition_holds(s, t, player, slot, face)
                    && ways::free_as_instant(s, t, player, slot, face)
            })
        })
    })
}
