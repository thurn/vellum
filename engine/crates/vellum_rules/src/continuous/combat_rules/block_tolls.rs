//! Costs to block some attackers ([`vellum_card::Governed::BlockCostAgainst`]), as "This creature
//! can't block creatures with power 3 or greater unless you pay {1}." and "Nonblue creatures can't
//! block creatures you control unless their controller pays 1 life for each blocking creature they
//! control." say (see [CR 509.1d]): "If any of the chosen creatures require paying costs to block,
//! the defending player determines the total cost to block."
//!
//! Each blocker owes such a cost once, if some attacker it blocks is one the cost names, so what a
//! block costs depends on both creatures. The permanents that say it are found as blockers are
//! declared. A game whose cards say none asks one test of its table.
//!
//! [CR 509.1d]: https://yawgatog.com/resources/magic-rules/#R5091d
//!
//! Implements: none. Reads the costs for the declaration of blockers.

use vellum_card::{CostPart, Governed, ManaCost, Objects};

use super::{add_checked, counted_cost, times};
use crate::bitboard::Bitboard;
use crate::continuous::rule_change::makers;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;

/// What a block costs: mana, and life that no mana pays for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BlockPrice {
    pub(crate) mana: ManaCost,
    pub(crate) life: u16,
}

impl BlockPrice {
    pub(crate) const NONE: Self = Self {
        mana: ManaCost::NONE,
        life: 0,
    };

    pub(crate) const fn of_mana(mana: ManaCost) -> Self {
        Self { mana, life: 0 }
    }

    pub(crate) fn is_zero(&self) -> bool {
        self.mana.is_zero() && self.life == 0
    }

    /// Both prices together, or [`Full`] where a count would not fit.
    pub(crate) fn plus(self, other: Self) -> Result<Self, Full> {
        Ok(Self {
            mana: add_checked(self.mana, other.mana)?,
            life: self.life.checked_add(other.life).ok_or(Full::here())?,
        })
    }
}

/// The cost that one permanent makes some creatures owe for blocking some attackers.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BlockToll<L: Layout> {
    /// The creatures that owe it.
    pub(crate) blockers: Bitboard<L::Slot>,
    /// The attackers it is owed for.
    pub(crate) attackers: Bitboard<L::Slot>,
    pub(crate) price: BlockPrice,
}

/// Whether some card of the game has a cost to block some attackers.
#[inline]
pub(crate) fn possible(t: &GameTable) -> bool {
    !t.rules_of(RuleKind::BlockCostAgainst).is_empty()
}

/// The costs in force that a creature of `player` could owe for blocking an attacking creature.
/// None, after one test, in a game with no such card. [`Full`] if a price can't be counted.
#[inline]
pub(crate) fn owed_by<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Result<Vec<BlockToll<L>>, Full> {
    if possible(t) {
        in_force(s, t, player)
    } else {
        Ok(Vec::new())
    }
}

#[cold]
#[inline(never)]
fn in_force<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Result<Vec<BlockToll<L>>, Full> {
    let mut tolls = Vec::new();
    for (maker, id, you) in makers(s, t, RuleKind::BlockCostAgainst) {
        let Governed::BlockCostAgainst {
            blockers,
            attackers,
            cost,
        } = t.rule(id).what
        else {
            unreachable!("a rule of kind `BlockCostAgainst`");
        };
        let words = s.words_of(maker);
        let creatures = (s.battlefield().iter().copied()).filter(|&slot| {
            if let Objects::All { filter, .. } = blockers {
                filter.matches(s, t, slot, you, &words)
            } else if blockers == Objects::AttachedTo {
                s.object(maker).attached_to() == Some(slot)
            } else {
                // The card table accepts no other blockers but [`Objects::This`].
                slot == maker
            }
        });
        let blockers_now: Bitboard<L::Slot> = creatures
            .filter(|&slot| s.controller(slot) == player)
            .collect();
        let attackers: Bitboard<L::Slot> = (s.battlefield().iter().copied())
            .filter(|&slot| {
                s.object(slot).is_attacking() && attackers.matches(s, t, slot, you, &words)
            })
            .collect();
        if blockers_now.is_empty() || attackers.is_empty() {
            continue;
        }
        let price = if let CostPart::Life(n) = *cost {
            BlockPrice {
                mana: ManaCost::NONE,
                life: n.into(),
            }
        } else if let CostPart::GenericFor(&amount) = *cost {
            BlockPrice::of_mana(counted_cost::generic_of(s, t, maker, amount)?)
        } else {
            unreachable!("the card table refuses any other cost to block")
        };
        // Each token of a stack makes the cost, but of itself alone.
        let made = if blockers == Objects::This {
            1
        } else {
            s.multiplicity(maker)
        };
        let life = u64::from(price.life).checked_mul(made);
        let price = BlockPrice {
            mana: times(price.mana, made)?,
            life: (life.and_then(|life| u16::try_from(life).ok())).ok_or(Full::here())?,
        };
        if !price.is_zero() {
            tolls.push(BlockToll {
                blockers: blockers_now,
                attackers,
                price,
            });
        }
    }
    Ok(tolls)
}

/// What `blocker` owes of `tolls` for blocking all of `attackers`: each toll once, however many of the
/// attackers it is owed for.
pub(crate) fn price<L: Layout>(
    tolls: &[BlockToll<L>],
    blocker: L::Slot,
    attackers: Bitboard<L::Slot>,
) -> Result<BlockPrice, Full> {
    (tolls.iter())
        .filter(|toll| toll.blockers.contains(blocker) && !(toll.attackers & attackers).is_empty())
        .try_fold(BlockPrice::NONE, |sum, toll| sum.plus(toll.price))
}
