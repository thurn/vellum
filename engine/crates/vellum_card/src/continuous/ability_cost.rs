//! A change to what activating some activated abilities costs ([`AbilityCost`]).

use super::rule_change::{AbilitySources, Governed, RuleChange, When};
use crate::effect::Players;
use crate::filter::Filter;

/// "[Sources'] activated abilities cost {N} less to activate": a cost reduction of `less`
/// generic mana to each activated ability of the sources it names, which a static ability of
/// another permanent makes. Activating an ability determines its total cost as casting a
/// spell does ([CR 602.2b]): "The remainder of the process for activating an ability is
/// identical to the process for casting a spell listed in rules 601.2b-i". So the reduction
/// is part of the total cost ([CR 601.2f]): "The total cost is the mana cost or alternative
/// cost (as determined in rule 601.2b), plus all additional costs and cost increases, and
/// minus all cost reductions." It reduces only generic mana ([CR 118.7a]): "Effects that
/// reduce a cost by an amount of generic mana affect only the generic mana component of that
/// cost."
///
/// `min_mana` is a floor on the mana the reduction leaves, as "This effect can't reduce the
/// mana in that cost to less than one mana." says; 0 means none. The floor limits this
/// reduction only. A cost that already has less mana than the floor keeps what it has,
/// and an ability with no mana in its cost costs no more.
///
/// The players of the [`RuleChange`] are those who activate the abilities, read for the
/// controller of the permanent with the static ability.
/// - Power Artifact's "Enchanted artifact's activated abilities cost {2} less to activate."
///   is [`AbilitySources::AttachedTo`], for each player.
/// - Training Grounds' "Activated abilities of creatures you control cost {2} less to
///   activate." is [`AbilitySources::Matching`] of creatures you control, for each player.
/// - Zirda, the Dawnwaker's "Abilities you activate that aren't mana abilities cost {2} less
///   to activate." is [`AbilitySources::Any`] for you, without `mana_abilities`.
///
/// With `mana_abilities` false, mana abilities are not reduced.
///
/// With `equip_only`, only equip abilities are reduced ([CR 702.6a]): "Equip is an activated
/// ability of Equipment cards." `targeting` narrows that to the activations that target an
/// object the filter accepts, as "Equip abilities you activate that target Cloud cost {2}
/// less to activate." does. Targets are chosen before the total cost is found
/// ([CR 601.2c], [CR 601.2f]), so such a reduction is read from the chosen targets. A source
/// that says `Filter::OneOf(&Objects::This)`, here or in `sources`, names the permanent
/// with the static ability. A `targeting` reduction has no `min_mana`.
///
/// [CR 602.2b]: https://yawgatog.com/resources/magic-rules/#R6022b
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
/// [CR 118.7a]: https://yawgatog.com/resources/magic-rules/#R1187a
/// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
/// [CR 702.6a]: https://yawgatog.com/resources/magic-rules/#R7026a
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AbilityCost {
    /// The sources whose activated abilities cost less.
    pub sources: AbilitySources,
    /// Whether mana abilities cost less too.
    pub mana_abilities: bool,
    /// The generic mana each activation costs less.
    pub less: u8,
    /// The least mana the reduction leaves in a cost; 0 for no floor.
    pub min_mana: u8,
    /// Whether only equip abilities cost less.
    pub equip_only: bool,
    /// The objects an activation must target to cost less; `None` for any activation.
    pub targeting: Option<&'static Filter>,
}

/// "~" as a filter: the permanent with the static ability, in [`AbilityCost::targeting`] and
/// [`AbilitySources::Matching`].
pub const fn names_maker(filter: &Filter) -> bool {
    matches!(filter, Filter::OneOf(crate::effect::Objects::This))
}

impl RuleChange {
    /// "[Sources'] activated abilities cost {`less`} less to activate. This effect can't
    /// reduce the mana in that cost to less than `min_mana` mana." for `players`
    /// ([`Governed::AbilityCosts`]).
    pub const fn ability_costs(players: Players, cost: AbilityCost) -> RuleChange {
        RuleChange {
            players,
            what: Governed::AbilityCosts(cost),
            when: When::AsUsual,
        }
    }
}
