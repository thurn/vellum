//! Paying a cost to attack some of whose symbols life may pay (see [CR 508.1h]): its Phyrexian
//! symbols, and those of a color that a rule lets life pay for.
//!
//! [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
//!
//! Implements: none. Asks for `combat::attack_cost`, its parent module.

use vellum_card::ManaCost;

use super::{AttackCosts, Summed, attacking, plus, tapping, total_with};
use crate::bitboard::Bitboard;
use crate::casting::color_for_life;
use crate::combat::attack_agreement;
use crate::combat::defenders::attack_cost_most;
use crate::continuous::combat_rules::phyrexian::phyrexian_attack_possible;
use crate::continuous::combat_rules::times;
use crate::continuous::rule_change::as_paid;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::mana::{self, Funds};
use crate::state::State;
use crate::table::GameTable;
use vellum_kernel::stacks::TokenMultiplicity as _;

impl<L: Layout> AttackCosts<L> {
    /// [`AttackCosts::pays`] where each creature not yet declared costs `per`, of which `life`
    /// are Phyrexian symbols.
    pub(super) fn pays_with(
        &self,
        s: &State<L>,
        t: &GameTable,
        per: ManaCost,
        life: ManaCost,
        n: u64,
        attackers: Bitboard<L::Slot>,
    ) -> Result<bool, Full> {
        let more = n.saturating_sub(self.declared.map_or(0, |(m, _)| m));
        let total = times::<L::Mana>(per, more).and_then(|more| match self.declared {
            None => Ok(more),
            Some((_, owed)) => plus(owed, more),
        });
        // The symbols that life may pay: those of the creatures declared, and of the others.
        let symbols = times::<L::Mana>(life, more).and_then(|more| match self.declared {
            Some(_) if phyrexian_attack_possible(t) => {
                plus(total_with(s, t, attacking(s), None, Summed::Life)?, more)
            }
            _ => Ok(more),
        });
        let (total, symbols) = match (total, symbols) {
            (Ok(total), Ok(symbols)) => (total, symbols),
            (Err(_), _) | (_, Err(_)) if L::Multiplicity::SUPPORTED => return Ok(false),
            (Err(full), _) | (_, Err(full)) => return Err(full),
        };
        if total.is_zero() {
            return Ok(true);
        }
        pays_total(s, t, &self.funds, (total, symbols), tapping(s, attackers))
    }
}

/// Whether the active player can pay `total` from `funds` with none of `tapped`, some of its symbols
/// with life where a rule lets them, and any of the Phyrexian ones, `phyrexian`. They can't pay as much
/// as they refused to pay for this attack ([`attack_cost_most`]).
pub(super) fn pays_total<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    funds: &Funds<L>,
    (total, phyrexian): (ManaCost<L::Mana>, ManaCost<L::Mana>),
    tapped: Bitboard<L::Slot>,
) -> Result<bool, Full> {
    let most = attack_cost_most(s);
    if most < u8::MAX && attack_agreement::mana_owed(total) > most {
        return Ok(false);
    }
    let player = s.turn().active();
    color_for_life::payable_phyrexian(s, t, player, total, phyrexian, |total, life| {
        let paying = mana::Paying::NOTHING.owing(life);
        let total = as_paid(s, t, player, total)?;
        Ok(funds.pays_without_outlets(s, t, total, tapped, paying))
    })
}

/// The Phyrexian symbols of the total cost to attack for the creatures declared, each as a
/// symbol of its color.
#[cold]
#[inline(never)]
pub(crate) fn phyrexian_owed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
) -> Result<ManaCost<L::Mana>, Full> {
    total_with(s, t, attacking(s), None, Summed::Life)
}
