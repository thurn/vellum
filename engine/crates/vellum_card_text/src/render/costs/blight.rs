//! Blight among the parts of a cost (see CR 701.68), and its reminder text.

use crate::CounterKind;
use crate::cost::{Chosen, CostAction, CostPart};
use crate::render::words::number;

/// The objects blight chooses: one creature its payer controls (CR 701.68a).
pub(super) fn blight_chosen() -> Chosen {
    match CostPart::blight(1) {
        CostPart::Chosen(_, chosen) => chosen,
        CostPart::This(_)
        | CostPart::Loyalty(_)
        | CostPart::LoyaltyX
        | CostPart::Life(_)
        | CostPart::LifeFor(_)
        | CostPart::LifeX
        | CostPart::GenericFor(_)
        | CostPart::ManaForOthersInGraveyard(_)
        | CostPart::OneOf(_)
        | CostPart::DiscardHand
        | CostPart::RevealHand
        | CostPart::GetPoison(_)
        | CostPart::PayCounters(..)
        | CostPart::PayCountersFor(..)
        | CostPart::PayCountersX(_)
        | CostPart::Mill(_)
        | CostPart::ExileTop(_)
        | CostPart::Choose(_)
        | CostPart::Materials(_)
        | CostPart::DiscardAtRandom(_)
        | CostPart::DiscardAtRandomX
        | CostPart::SpendOnlyOnX(_)
        | CostPart::ItsManaCost
        | CostPart::OpponentGainsLife(_)
        | CostPart::PaidCardManaCost
        | CostPart::GenericMana(_)
        | CostPart::Granter(_)
        | CostPart::Behold(_)
        | CostPart::BeholdAndExile(_)
        | CostPart::BeholdMany { .. } => unreachable!("blight chooses a creature"),
    }
}

/// Blight's reminder text, for a cost with a blight part among its parts or their alternatives:
/// "(To blight 2, put two -1/-1 counters on a creature you control.)".
pub(in crate::render) fn blight_reminder(parts: &[CostPart]) -> Option<String> {
    parts.iter().find_map(|part| match part {
        CostPart::Chosen(CostAction::PutCounters(CounterKind::MinusOne, n), chosen)
            if *chosen == blight_chosen() =>
        {
            let counters = if *n == 1 {
                "a -1/-1 counter".to_owned()
            } else {
                format!("{} -1/-1 counters", number(*n))
            };
            Some(format!(
                "(To blight {n}, put {counters} on a creature you control.)"
            ))
        }
        CostPart::OneOf(costs) => costs.iter().find_map(|c| blight_reminder(c.parts())),
        CostPart::This(_)
        | CostPart::Chosen(..)
        | CostPart::Loyalty(_)
        | CostPart::LoyaltyX
        | CostPart::Life(_)
        | CostPart::LifeFor(_)
        | CostPart::LifeX
        | CostPart::GenericFor(_)
        | CostPart::ManaForOthersInGraveyard(_)
        | CostPart::DiscardHand
        | CostPart::RevealHand
        | CostPart::GetPoison(_)
        | CostPart::PayCounters(..)
        | CostPart::PayCountersFor(..)
        | CostPart::PayCountersX(_)
        | CostPart::Mill(_)
        | CostPart::ExileTop(_)
        | CostPart::Choose(_)
        | CostPart::Materials(_)
        | CostPart::DiscardAtRandom(_)
        | CostPart::DiscardAtRandomX
        | CostPart::SpendOnlyOnX(_)
        | CostPart::ItsManaCost
        | CostPart::OpponentGainsLife(_)
        | CostPart::PaidCardManaCost
        | CostPart::GenericMana(_)
        | CostPart::Granter(_)
        | CostPart::Behold(_)
        | CostPart::BeholdAndExile(_)
        | CostPart::BeholdMany { .. } => None,
    })
}
