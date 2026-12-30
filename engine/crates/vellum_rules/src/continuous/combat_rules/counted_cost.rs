//! A cost to attack or block whose generic mana is counted as attackers or blockers are declared:
//! "{1} for each +1/+1 counter on it" ([`vellum_card::Governed::CombatCostOnBy`],
//! [`vellum_card::Governed::AttackCostWithPlaneswalkersBy`]).
//!
//! Implements: none. The declarations of attackers and blockers pay the cost.

use vellum_card::{Amount, Governed, ManaCost};

use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// {1} for each of `amount`, as it is now for the permanent `maker` and its controller.
pub(super) fn generic_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    maker: L::Slot,
    amount: Amount,
) -> Result<ManaCost, Full> {
    let you = s.controller(maker);
    let n = crate::interpret::amount_for_chosen(s, t, maker, you, amount, None)?;
    super::times::<u8>(ManaCost::generic(1), n.into())
}

/// What the rule change `what` of the permanent `maker` makes attacking or blocking with a creature
/// cost, fixed or counted ([`crate::state::RuleKind::CombatCostOn`]).
pub(super) fn on_a_creature<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    maker: L::Slot,
    what: Governed,
) -> Result<ManaCost, Full> {
    if let Governed::CombatCostOnBy(_, &amount) = what {
        return generic_of(s, t, maker, amount);
    }
    let (Governed::CombatCostOn(_, cost) | Governed::AttackCostOn(_, cost)) = what else {
        unreachable!("a rule change of the kind that makes a creature's combat cost mana");
    };
    Ok(cost)
}
