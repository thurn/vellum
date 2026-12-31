//! An outlet's payment that begins with the first activated ability of an artifact this turn, where
//! that one costs less ([`super::super::super::firsts`]).
//!
//! Implements: none. Begins the search of `mana::rich::outlets`.

use std::collections::BTreeSet;

use crate::bitboard::Bitboard;
use crate::card::CostAction;
use crate::fixed::Full;
use crate::layout::Layout;

use super::super::{Extra, RichSupply, each_units_payment};
use super::{Position, Search};

impl<L: Layout> Search<'_, L> {
    /// Whether the cost is paid by a payment that first activates a mana ability of `extras` whose
    /// price is lower for being the first of an artifact, paid from the floating mana of `pool`,
    /// and then what the search finds. Only one that taps or uses up its source is tried, since the
    /// search goes on without it.
    #[cold]
    #[inline(never)]
    pub(super) fn pays_after_first(
        &self,
        extras: &[Extra<L>],
        pool: &RichSupply,
        seen: &mut BTreeSet<Position<L>>,
    ) -> Result<bool, Full> {
        for extra in extras {
            for act in (extra.activations.iter()).filter(|act| act.first.is_first()) {
                for slot in extra.members.one_per_stack().sorted(|slot| slot) {
                    let taps = act.ability.is_none_or(|id| {
                        (self.s.abilities(self.t, slot))
                            .any(|(of, a)| of == id && a.cost().does(CostAction::Tap))
                    });
                    let (mut gone, mut tapped) = (Bitboard::EMPTY, Bitboard::EMPTY);
                    if act.consumed {
                        gone.insert(slot);
                    } else if taps {
                        tapped.insert(slot);
                    } else {
                        continue;
                    }
                    let unpaid = each_units_payment(pool, act.price, &mut |left| {
                        act.each_units_split(&left, &RichSupply::NONE, &mut |pool, restricted| {
                            Ok(!self.pays_from(gone, tapped, &pool, &restricted, seen)?)
                        })
                    })?;
                    if !unpaid {
                        return Ok(true);
                    }
                }
            }
        }
        Ok(false)
    }
}
