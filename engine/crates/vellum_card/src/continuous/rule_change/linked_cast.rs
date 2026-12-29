//! [`LinkedCast`]: the terms of a permission to cast spells from among the cards exiled with a
//! permanent, where the permission limits which cards, how many or for what cost.

use crate::cost::CostPart;
use crate::effect::Amount;
use crate::filter::Filter;

/// What [`Governed::LinkedCast`](super::Governed::LinkedCast) says of the spells it lets its
/// controller cast from among the cards exiled with a permanent ([CR 607.2a]): "The second ability
/// refers only to cards in the exile zone that were put there as a result of an instruction to
/// exile them in the first ability." Every spell keeps its normal timing. The kernel refuses the
/// combinations that no rules code reads (`vellum_kernel::rule_changes`).
///
/// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
#[derive(Clone, Copy, Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is one phrase the permission may say"
)]
pub struct LinkedCast {
    /// The spells it allows, read of the face being cast.
    pub filter: Filter,
    /// "From among cards you own".
    pub own_only: bool,
    /// "Exiled with this permanent this turn", whoever controlled the permanent as it exiled them.
    pub this_turn: bool,
    /// "With mana value less than or equal to [an amount]", as the amount is when the player begins
    /// to cast the spell. Only a permission that casts for nothing says one, so X is 0.
    pub max: Option<&'static Amount>,
    /// "Once each turn": each permanent that says it lets each player who controls it cast one
    /// spell each turn, whoever's turn it is.
    pub once: bool,
    /// What the player pays beside the spell's other costs (see CR 601.2f), which makes the cast a
    /// way of its own ([`crate::AddedGrant`]).
    pub extra: &'static [CostPart],
    /// "Without paying its mana cost", the only way this permission lets a spell be cast (see
    /// CR 118.9).
    pub free: bool,
}

impl LinkedCast {
    /// Every spell, any number of times, for its own costs.
    pub const PLAIN: LinkedCast = LinkedCast {
        filter: Filter::Any,
        own_only: false,
        this_turn: false,
        max: None,
        once: false,
        extra: &[],
        free: false,
    };
}
