//! The planeswalkers that can't be attacked, as "The Aetherspark can't be attacked" says.
//!
//! Such an ability restricts the declaration of attackers alone. A creature that an effect puts
//! onto the battlefield attacking may still attack the planeswalker (see [CR 508.4c]): "A creature
//! that's put onto the battlefield attacking or that is stated to be attacking isn't affected by
//! requirements or restrictions that apply to the declaration of attackers." So `arrival` reads
//! [`super::attack_targets`] instead.
//!
//! Implements: none. The parent module declares what a creature may attack (CR 508.1).
//!
//! [CR 508.4c]: https://yawgatog.com/resources/magic-rules/#R5084c

use crate::continuous::rule_change;
use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::state::{RuleKind, State};
use crate::table::GameTable;

/// What a creature declared as an attacker can attack: [`super::attack_targets`] less the
/// planeswalkers that can't be attacked. One test while no card of the game says so.
pub(crate) fn declared_targets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let mut list = super::attack_targets(s)?;
    if !t.rules_of(RuleKind::CantBeAttacked).is_empty() {
        list.retain(
            |opt| !matches!(*opt, Opt::Defender(Some(slot)) if cant_be_attacked(s, t, slot)),
        );
    }
    Ok(list)
}

/// Whether an ability of the planeswalker in `slot` says that it can't be attacked now. One that
/// has lost the ability can be, and so can one whose ability's condition is false.
pub fn cant_be_attacked<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let of_kind = t.rules_of(RuleKind::CantBeAttacked);
    !of_kind.is_empty() && rule_change::says_of_itself(s, t, slot, of_kind)
}
