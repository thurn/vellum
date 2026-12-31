//! Paying a cost to attack some of whose symbols life may pay (see [CR 508.1h]): its Phyrexian
//! symbols, and those of a color that a rule lets life pay for. Also the life that a cost asks for
//! outright ([`vellum_card::Governed::AttackLifeCost`]).
//!
//! [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
//!
//! Implements: none. Asks for `combat::attack_cost`, its parent module.

use vellum_card::ManaCost;

use super::{AttackCosts, Summed, attackers_of, plus, tapping, total_with};
use crate::bitboard::Bitboard;
use crate::casting::color_for_life;
use crate::combat::attack_agreement;
use crate::combat::defenders::attack_cost_most;
use crate::continuous::combat_rules::phyrexian::attack_life_possible;
use crate::continuous::combat_rules::times;
use crate::continuous::layers;
use crate::continuous::rule_change::as_paid;
use crate::fixed::Full;
use crate::game::{Game, life};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::mana::{self, Funds};
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::GameTable;
use vellum_kernel::stacks::TokenMultiplicity as _;
use vellum_kernel::{Number as _, UnsignedNumber as _};

impl<L: Layout> AttackCosts<L> {
    /// [`AttackCosts::pays`] where each creature not yet declared costs `per`, of which `life`
    /// is the life in it ([`Summed::Life`]).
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
        // The life of the creatures declared, and of the others.
        let symbols = times::<L::Mana>(life, more).and_then(|more| match self.declared {
            Some(_) if attack_life_possible(t) => plus(
                total_with(
                    s,
                    t,
                    attackers_of(s, self.funds.player()),
                    None,
                    Summed::Life,
                )?,
                more,
            ),
            _ => Ok(more),
        });
        let (total, symbols) = match (total, symbols) {
            (Ok(total), Ok(symbols)) => (total, symbols),
            (Err(_), _) | (_, Err(_)) if L::Multiplicity::SUPPORTED => return Ok(false),
            (Err(full), _) | (_, Err(full)) => return Err(full),
        };
        if total.is_zero() && symbols.is_zero() {
            return Ok(true);
        }
        pays_total(s, t, &self.funds, (total, symbols), tapping(s, attackers))
    }
}

/// Whether the player whose `funds` these are can pay `total` with none of `tapped`, some of its symbols
/// with life where a rule lets them, and any of the Phyrexian ones of `life`, beside the life that is
/// owed outright, its generic amount ([`Summed::Life`]). They can't pay as much
/// as they refused to pay for this attack ([`attack_cost_most`]).
pub(super) fn pays_total<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    funds: &Funds<L>,
    (total, life): (ManaCost<L::Mana>, ManaCost<L::Mana>),
    tapped: Bitboard<L::Slot>,
) -> Result<bool, Full> {
    let player = funds.player();
    let most = attack_cost_most(s, player);
    let outright = life.generic.to_u64();
    if most < u8::MAX && (attack_agreement::mana_owed(total) > most || outright > u64::from(most)) {
        return Ok(false);
    }
    if !can_pay_outright(s, t, player, outright) {
        return Ok(false);
    }
    if total.is_zero() {
        return Ok(true);
    }
    let beside = u16::try_from(outright).unwrap_or(u16::MAX);
    color_for_life::payable_phyrexian(s, t, player, total, life, outright, |total, life| {
        let paying = mana::Paying::NOTHING.owing(beside.saturating_add(life));
        let total = as_paid(s, t, player, total)?;
        Ok(funds.pays_without_outlets(s, t, total, tapped, paying))
    })
}

/// The Phyrexian symbols of the total cost to attack for the creatures `player` declared, each as a
/// symbol of its color.
#[cold]
#[inline(never)]
pub(crate) fn phyrexian_owed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Result<ManaCost<L::Mana>, Full> {
    total_with(s, t, attackers_of(s, player), None, Summed::Life)
}

/// Whether `player` can pay `amount` life (see CR 119.4).
pub(crate) fn can_pay_outright<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    amount: u64,
) -> bool {
    amount == 0
        || L::Life::try_from_u64(amount)
            .is_some_and(|amount| life::can_pay_total(s, t, player, amount))
}

/// The life that `attackers` cost outright, which no mana pays for
/// ([`vellum_card::Governed::AttackLifeCost`]). Zero, after one look at the costs of the game, where
/// no card says it.
pub(in crate::combat) fn life_owed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attackers: Bitboard<L::Slot>,
) -> Result<u64, Full> {
    if !attack_life_possible(t) {
        return Ok(0);
    }
    Ok(total_with(s, t, attackers, None, Summed::Life)?
        .generic
        .to_u64())
}

/// Has `player` pay the life that `attackers` cost outright. It is paid before any mana
/// (see [CR 508.1j]): "Once the player has enough mana in their mana pool, they pay all costs in any
/// order." So a mana ability activated for the rest of the cost can't take the life that this needs.
///
/// [CR 508.1j]: https://yawgatog.com/resources/magic-rules/#R5081j
pub(super) fn pay_outright<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    attackers: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let owed = life_owed(s, t, attackers)?;
    pay_life(s, t, sink, player, owed)
}

/// Has `player` pay `owed` life, a cost to attack or block that no mana pays for. Nothing happens for 0.
pub(in crate::combat) fn pay_life<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    owed: u64,
) -> Result<(), Full> {
    if owed == 0 {
        return Ok(());
    }
    let amount = L::Life::try_from_u64(owed).ok_or(Full::here())?;
    life::pay(&mut Game::new(s, t, sink), player, amount)?;
    layers::refresh(s, t, sink)
}
