//! The values of X at which the permanents that a spell may target can change, because one has
//! protection from a mana value and the spell's X is part of its own (see CR 202.3e).
//!
//! Implements: none. Protection is in `crate::replacement::protection`.

use vellum_kernel::query::face_mana_value;

use super::{Itself, XTargets};
use crate::card::{Castings, Face};
use crate::decision::OPTIONS;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::protection::mana_values_read;
use crate::state::State;
use crate::table::GameTable;

/// Whether the X of the spell `itself` may decide which permanents have protection from it. Never
/// for an ability, whose source has its mana value whatever X is.
pub(in crate::casting) fn reads_x<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    itself: &Itself<L>,
) -> bool {
    !starts(s, t, Seat::default(), itself, 0).is_empty()
}

impl<'a, L: Layout> XTargets<'a, L> {
    /// [`XTargets::of`] for a spell, modal or not, that some permanent has protection from with one
    /// X and not with another. None where every X leaves it the same targets.
    #[cold]
    #[inline(never)]
    pub(in crate::casting) fn beside_protection(
        s: &'a State<L>,
        t: &'a GameTable,
        face: &'a Face,
        costs: Castings,
        player: Seat,
        itself: Itself<L>,
    ) -> Option<Self> {
        reads_x(s, t, &itself).then_some(())?;
        Some(Self::with(
            s,
            t,
            face,
            costs,
            face.spell_ability_with(costs)?,
            player,
            itself,
        ))
    }
}

/// The values of X from `least` at which the protection of some permanent from the spell `itself`
/// may begin or end, `least` among them, and none where no X matters to one. Between two of them
/// each permanent answers alike for every X.
///
/// Where a permanent asks whether the mana value is odd, it may answer alike only for every second
/// X. The value after each start is one too then, and so is every value that one decision can list.
/// So are those where a player who must spend all of some mana can pay for an X and not for a
/// smaller one.
pub(super) fn starts<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    itself: &Itself<L>,
    least: u64,
) -> Vec<u64> {
    let (Some(slot), Some((face, _))) = (itself.spell, itself.cast) else {
        return Vec::new();
    };
    let Some(read) = mana_values_read(s, t) else {
        return Vec::new();
    };
    let def = t.def(s.definition(slot).record(t).0);
    let without = face_mana_value(def, face, 0);
    let each = face_mana_value(def, face, 1).saturating_sub(without);
    if each == 0 {
        return Vec::new();
    }
    let mut starts = vec![least];
    starts.extend(
        (read.changes.iter())
            .filter_map(|change| change.checked_sub(without))
            .map(|more| more.div_ceil(each))
            .filter(|&x| x > least),
    );
    let parity = read.parity && each % 2 == 1;
    if parity {
        for at in 0..starts.len() {
            starts.push(starts[at].saturating_add(1));
        }
    }
    if parity || crate::mana::plays_from_lands(s, t, player) {
        starts.extend(least..=least.saturating_add(OPTIONS as u64));
    }
    starts
}
