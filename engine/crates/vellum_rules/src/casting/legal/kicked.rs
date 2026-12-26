//! Offering a spell with multikicker that can be paid for only once it is kicked.
//!
//! Volshe Tideturner's mana, "Spend this mana only to cast an instant or sorcery spell or a kicked
//! spell", pays for no part of a creature spell that isn't kicked. How many times a multikicker
//! cost is paid is asked only once the spell is being cast ([`super::super::replicate`]), so the
//! offer asks here whether one payment makes the whole cost payable.
//!
//! Implements: none. Rechecks a cast that its parent module refused (see CR 601.3).

use super::refusal::{keep_furthest, refused_apart};
use super::{Castings, Face, FaceIx, Layout, Situation, State, base_spell_cost, x_range_start};
use crate::card::{CastingIx, CastingOption};
use crate::casting::costs::From;
use crate::decision::Refusal;
use crate::table::GameTable;

/// Why the player may not cast `face` of the card in `slot` with `costs`, which the parent module's
/// check found to be `refusal` with no payment of a multikicker cost, or none if they may cast it
/// kicked (see [CR 702.33d]): "If a spell's controller declares the intention to pay any of that
/// spell's kicker costs, that spell has been 'kicked.'"
///
/// One payment decides it: a spell kicked more often costs at least as much, and the same mana
/// may pay for it. No card has both multikicker and a Phyrexian symbol, and the only one with
/// multikicker and {X} is an instant, which such mana pays for unkicked, so neither is tried here:
/// the questions about X and Phyrexian symbols come before the one about multikicker.
///
/// [CR 702.33d]: https://yawgatog.com/resources/magic-rules/#R70233d
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn refusal<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face_index: FaceIx,
    face: &'static Face,
    costs: Castings,
    from: From,
    increase: u8,
    refusal: Refusal<L>,
) -> Option<Refusal<L>> {
    let mut most = Some(refusal);
    let Some(index) = (face.casting.iter())
        .position(|option| matches!(option, CastingOption::Multikicker(_)))
        .and_then(|index| u8::try_from(index).ok())
        .filter(|&index| !costs.contains(CastingIx::new(index)))
    else {
        return most;
    };
    let kicked = costs.with(index);
    let (grants, free) = (t.keyed_grants(), from.free());
    if x_range_start(face, kicked, grants, free).is_some()
        || base_spell_cost(face, kicked, grants, 0, 0, free).phyrexian() > 0
    {
        return most;
    }
    // Its timing was checked before its cost was.
    let refusal = refused_apart(
        s, t, now, slot, face_index, face, kicked, from, increase, true, &mut false,
    )?;
    keep_furthest(&mut most, refusal);
    most
}
