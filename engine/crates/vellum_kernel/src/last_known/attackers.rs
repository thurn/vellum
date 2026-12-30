//! What a "whenever one or more creatures attack" ability asks of those creatures once they have
//! left.
//!
//! Implements: none. Keeps rows for the rules that read them.

use vellum_card::{Ability, Amount, Filter, Node, Objects, Stat, TriggerEvent};

/// Whether `ability`, which triggers on a declaration of attackers, counts those that have some
/// characteristic, "if any of those creatures have power or toughness equal to the chosen number",
/// reads "their total power" (Vulpine Harvester) or "the greatest power among those creatures".
/// Its attackers are then carried as entrants are ([`crate::State::carry_entrants`]), so that one
/// that leaves before the ability resolves is read as it last existed on the battlefield
/// (see [CR 608.2h]): "if it's no longer in that zone ... the effect uses the object's last known
/// information." Whether one is attacking is no characteristic, so Mangara, the Diplomat's "if two
/// or more of those creatures are attacking you" keeps no row.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
pub fn asks_of_attackers(ability: &Ability) -> bool {
    let attacked = ability.trigger().is_some_and(|trigger| {
        matches!(
            trigger.event,
            TriggerEvent::PlayerAttacks(_) | TriggerEvent::OpponentsHitTogether
        )
    });
    if !attacked {
        return false;
    }
    let mut asks = false;
    ability.walk(&mut |node| {
        // "Their total power" or "the greatest power among" the creatures that were declared.
        asks |= matches!(
            node,
            Node::Amount(
                Amount::Power(Objects::Carried)
                    | Amount::Greatest(_, Objects::Carried)
                    | Amount::Least(_, Objects::Carried)
            )
        );
        if let Node::Amount(Amount::Count(Objects::Matching(Objects::Carried, filter))) = node {
            asks |= super::reads_characteristics(filter)
                || matches!(filter, Filter::ChosenNumberIs(stats)
                    if !stats.contains(&Stat::ManaValue));
        }
    });
    asks
}
