//! What a payment of a cost with {S} asks of the mana it spends (see [CR 107.4h]): "a cost that can
//! be paid with one mana of any type produced by a snow source".
//!
//! Such mana is marked as it is made, as mana that a spell counts is ([`super::marked`]).
//!
//! [CR 107.4h]: https://yawgatog.com/resources/magic-rules/#R1074h
//!
//! Implements: none. [`crate::mana::snow`] declares the rule.

use vellum_card::Ability;
use vellum_kernel::mana_memory::RememberedMana;
use vellum_kernel::mana_memory::marks::ManaMark;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::{Paying, spend_counted};
use crate::card::ManaColor;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::{Capability, GameTable};

impl<L: Layout> Paying<L> {
    /// The same payment, for activating `ability`, whose cost may have {S}. One AND in a game that
    /// marks no mana.
    #[inline]
    pub(crate) fn snowy(self, t: &GameTable, ability: &Ability) -> Self {
        if t.can(Capability::MarksMana) && ability.cost().mana.snow() > 0 {
            let snow = t.mana_mark(ManaMark::Snow).map_or(0, |mark| 1 << mark);
            Paying { snow, ..self }
        } else {
            self
        }
    }

    /// Whether some of the cost is {S}, so that a plan is judged by how much snow mana it spends.
    #[inline]
    pub(in crate::mana) fn asks_snow(&self) -> bool {
        self.snow != 0
    }

    /// The same payment, once every {S} of its cost is paid: any mana pays the rest.
    #[inline]
    pub(in crate::mana) fn past_snow(self) -> Self {
        Paying { snow: 0, ..self }
    }

    /// The same payment, by a plan for a cost with `snow` {S} symbols ([`spend_planned`]).
    #[inline]
    pub(in crate::mana) fn owing_snow(self, snow: u64) -> Self {
        Paying {
            snow_owed: snow,
            ..self
        }
    }

    /// Whether `mana`, in a pool, is from a snow source.
    pub(in crate::mana) fn is_snow(&self, mana: &RememberedMana<L>) -> bool {
        mana.marks & self.snow != 0
    }

    /// Whether `player` has floating mana of `color` from a snow source in their pool's counts,
    /// which this payment spends before their other mana of the color.
    pub(in crate::mana) fn has_snow(&self, s: &State<L>, player: Seat, color: ManaColor) -> bool {
        let mut marked = s.player(player).marked_mana().iter();
        marked.any(|m| m.color == color && m.chosen_type > 0 && self.is_snow(m))
    }
}

/// Spends `amount` mana of `color` from the pool's counts for a plan, as [`spend_counted`] does. Of a
/// cost with {S}, it spends snow mana first only for the {S} symbols still owed, and then other mana
/// first, so that a player who floats both keeps snow mana for the next {S}.
#[inline]
pub(in crate::mana) fn spend_planned<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    color: ManaColor,
    amount: L::Mana,
    paying: &mut Paying<L>,
) -> Result<(), Full> {
    if paying.asks_snow() {
        spend_sparing(s, t, player, color, amount, paying)
    } else {
        spend_counted(s, t, player, color, amount, paying)
    }
}

#[cold]
#[inline(never)]
fn spend_sparing<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    color: ManaColor,
    amount: L::Mana,
    paying: &mut Paying<L>,
) -> Result<(), Full> {
    let held = (s.player(player).marked_mana().iter())
        .filter(|m| m.color == color && paying.is_snow(m))
        .fold(0, |sum: u64, m| sum + u64::from(m.chosen_type));
    let snow = held.min(paying.snow_owed).min(amount.to_u64());
    paying.snow_owed -= snow;
    let rest = amount.to_u64() - snow;
    for (n, paying) in [(snow, *paying), (rest, paying.past_snow())] {
        if n > 0 {
            let n = L::Mana::try_from_u64(n).ok_or(Full::here())?;
            spend_counted(s, t, player, color, n, &paying)?;
        }
    }
    Ok(())
}
