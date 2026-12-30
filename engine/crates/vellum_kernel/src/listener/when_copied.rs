//! Which abilities that a copy exception gives a permanent the engine keeps with those that
//! effects grant it.
//!
//! Implements: none. Says which abilities of a copy the layers write into the table of grants.

use vellum_card::{Ability, AbilityKind, Amount, Replaced, Rewrite};

use super::when_granted::goads_a_group;

/// Whether the layers keep `ability`, which a copy exception gives a permanent
/// ([`vellum_card::CopyChange::Has`]), with the abilities granted to it
/// ([`crate::State::copy_grants`]), where every reader of its abilities finds it
/// ([`crate::State::abilities`]). They keep one that is activated, one whose continuous effect
/// they apply, toxic, which combat damage reads among a creature's abilities, one that has
/// the copy enter with counters ([`enters_with_fixed_counters`]), one that goads a group of
/// creatures ([`crate::State::goaders_of`]), one that changes what activating abilities costs,
/// and a rule about the copy itself, such as "This creature can't be blocked." (see
/// [CR 707.9a]): "This ability becomes part of the copiable values for the copy, along with any
/// other abilities that were copied."
///
/// A triggered ability is matched apart, from the copiable values
/// ([`crate::query::Copiable::given_abilities`]). An ability of any other kind would do nothing,
/// so a game table refuses a card whose copy exception gives one
/// ([`crate::table::TableError::Granted`]).
///
/// [CR 707.9a]: https://yawgatog.com/resources/magic-rules/#R7079a
pub fn kept_with_grants(ability: &Ability) -> bool {
    matches!(ability.kind(), AbilityKind::Activated | AbilityKind::Mana)
        || ability.layer().is_some()
        || ability.toxic_value().is_some()
        || changes_ability_costs(ability)
        || exempts_legend_rule(ability)
        || enters_with_fixed_counters(ability)
        || goads_a_group(ability)
        || ability.commander_keyword_of().is_some()
        || super::when_granted::rule_of_its_own(ability)
}

/// Whether `ability` is a static ability that changes what activating abilities costs, as
/// "This Equipment's equip abilities cost {2} less to activate." does. A copy exception may
/// give one (see [CR 707.9a]): it is kept with the permanent's granted abilities
/// ([`crate::State::copy_grants`]), whose rule changes are read with the permanent's own.
///
/// [CR 707.9a]: https://yawgatog.com/resources/magic-rules/#R7079a
pub(crate) fn changes_ability_costs(ability: &Ability) -> bool {
    ability.kind() == AbilityKind::Static
        && ability
            .rule()
            .is_some_and(|rule| rule.what.ability_cost().is_some())
}

/// Whether `ability` is a static ability that exempts permanents from the legend rule, as
/// "The 'legend rule' doesn't apply to permanents you control." does. A copy exception may
/// give one (see [CR 707.9a]): it is kept with the permanent's granted abilities
/// ([`crate::State::copy_grants`]), whose rule changes are read with the permanent's own.
///
/// [CR 707.9a]: https://yawgatog.com/resources/magic-rules/#R7079a
pub(crate) fn exempts_legend_rule(ability: &Ability) -> bool {
    ability.kind() == AbilityKind::Static
        && ability
            .rule()
            .is_some_and(|rule| matches!(rule.what, vellum_card::Governed::LegendRule(_)))
}

/// Whether `ability` has its own permanent enter with a fixed number of counters, as vanishing's
/// "This permanent enters with three time counters on it" does. A copy exception may give one (see
/// [CR 707.9a]): `vellum_rules` applies it as the copy enters, and it is kept with the permanent's
/// granted abilities ([`crate::State::copy_grants`]), where a reader that asks whether the permanent
/// has the keyword finds it.
///
/// [CR 707.9a]: https://yawgatog.com/resources/magic-rules/#R7079a
pub fn enters_with_fixed_counters(ability: &Ability) -> bool {
    ability.condition().is_none()
        && ability.replacement().is_some_and(|replacement| {
            replacement.replaces == Replaced::ThisEnters
                && matches!(
                    replacement.rewrite,
                    Rewrite::EntersWithCounters(_, Amount::Fixed(_))
                )
        })
}
