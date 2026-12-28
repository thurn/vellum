//! Whether the layers read combat or the turn's entries as they apply a static ability.
//!
//! Implements: none. The parent module says which inputs mark the results stale.

use super::{
    Amount, Inputs, affected_mentions, inputs_read, mentions_attacking, mentions_block,
    mentions_entered,
};

/// Whether the layers read which creatures are attacking as they apply `spec`: to find what it
/// affects, for its "as long as" or for an amount.
pub(super) fn reads_attackers(spec: &vellum_card::LayerSpec) -> bool {
    affected_mentions(spec, mentions_attacking)
        || (spec.condition.as_ref())
            .is_some_and(|condition| inputs_read(condition).contains(Inputs::ATTACKERS))
        || (spec.modifications.iter())
            .filter_map(|m| m.pt_amounts())
            .flat_map(|(power, toughness)| [power, toughness])
            .flatten()
            // Bushido X may count the attacking creatures.
            .any(|amount| {
                amount_mentions(amount, mentions_attacking) || counts_bushido_points(amount)
            })
}

/// Whether `amount` adds up bushido points.
pub(super) fn counts_bushido_points(amount: &Amount) -> bool {
    let mut found = false;
    amount.walk(&mut |node| {
        found |= matches!(node, vellum_card::Node::Amount(Amount::BushidoPoints(_)));
    });
    found
}

/// Whether the layers read [`Inputs::BLOCKS`] as they apply `spec`: to find what it affects, for its
/// "as long as" or for an amount.
pub(super) fn reads_blocks(spec: &vellum_card::LayerSpec) -> bool {
    affected_mentions(spec, mentions_block)
        || (spec.condition.as_ref())
            .is_some_and(|condition| inputs_read(condition).contains(Inputs::BLOCKS))
        || (spec.modifications.iter())
            .filter_map(|m| m.pt_amounts())
            .flat_map(|(power, toughness)| [power, toughness])
            .flatten()
            .any(|amount| amount_mentions(amount, mentions_block))
}

/// Whether the layers read which permanents entered or were given counters this turn as they apply `spec`: to find what
/// it affects, for its "as long as" or for an amount. The beginning of a turn changes the answer.
pub(super) fn reads_entries(spec: &vellum_card::LayerSpec) -> bool {
    affected_mentions(spec, mentions_entered)
        || (spec.condition.as_ref()).is_some_and(|condition| {
            crate::static_ability::condition::reads_filter(condition, mentions_entered)
        })
        || (spec.modifications.iter())
            .filter_map(|m| m.pt_amounts())
            .flat_map(|(power, toughness)| [power, toughness])
            .flatten()
            .any(|amount| amount_mentions(amount, mentions_entered))
}

/// Whether a filter inside `amount` satisfies `mentions`.
pub(super) fn amount_mentions(amount: &Amount, mentions: fn(vellum_card::Filter) -> bool) -> bool {
    let mut found = false;
    amount.walk(&mut |node| {
        found |= matches!(node, vellum_card::Node::Filter(filter) if mentions(*filter));
    });
    found
}
