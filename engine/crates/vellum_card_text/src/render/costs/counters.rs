//! Costs paid with life or the payer's own counters, energy above all: "{E}{E}", "X {E}" and "an
//! amount of {E} equal to its mana value" (see CR 107.14).

use crate::CounterKind;
use crate::cost::{Cost, CostPart};
use crate::effect::Amount;
use crate::render::Ctx;
use crate::render::words::{counted, list, mana_text};

/// Counter symbols for a payment, or the amount and kind for an unnamed symbol. A payment of no
/// energy is "0 {E}", since no symbol would say what is paid.
pub fn counter_payment(kind: CounterKind, count: u8) -> String {
    if kind != CounterKind::Energy {
        let name = kind.name();
        return counted(
            count,
            &format!("{name} counter"),
            &format!("{name} counters"),
        );
    }
    if count == 0 {
        "0 {E}".to_owned()
    } else {
        "{E}".repeat(usize::from(count))
    }
}

/// What the counters of `kind` are called after an amount: "{E}", "poison counters".
fn counters(kind: CounterKind) -> String {
    if kind == CounterKind::Energy {
        "{E}".to_owned()
    } else {
        format!("{} counters", kind.name())
    }
}

/// What "Pay X {E}" pays ([`CostPart::PayCountersX`]): "X {E}".
pub(super) fn x_counter_payment(kind: CounterKind) -> String {
    format!("X {}", counters(kind))
}

/// The payer's own counters that a part of an activation cost takes: "{E}{E}" or "X {E}". None for
/// any other part.
pub fn own_counters_paid(part: &CostPart) -> Option<String> {
    if let CostPart::PayCounters(kind, n) = *part {
        Some(counter_payment(kind, n))
    } else if let CostPart::PayCountersX(kind) = *part {
        Some(x_counter_payment(kind))
    } else {
        None
    }
}

/// What a player pays for a cost an effect offers, as the object of "pay": "{4}", "2 life",
/// "{E}{E}{E}", "{2} and 2 life". Mana comes first, then each part in the order printed.
pub(in crate::render) fn paid(cost: Cost) -> String {
    let mut paid = Vec::new();
    if !cost.mana.is_zero() || cost.parts().is_empty() {
        paid.push(mana_text(cost.mana));
    }
    for part in cost.parts() {
        paid.push(match *part {
            CostPart::Life(n) => format!("{n} life"),
            CostPart::PayCounters(kind, n) => counter_payment(kind, n),
            CostPart::This(_)
            | CostPart::LifeFor(_)
            | CostPart::LifeX
            | CostPart::GenericFor(_)
            | CostPart::PayCountersFor(..)
            | CostPart::PayCountersX(_)
            | CostPart::Chosen(..)
            | CostPart::Loyalty(_)
            | CostPart::OneOf(_)
            | CostPart::DiscardHand
            | CostPart::Mill(_)
            | CostPart::Choose(_)
            | CostPart::Materials(_)
            | CostPart::DiscardAtRandom(_)
            | CostPart::ItsManaCost
            | CostPart::Granter(_)
            | CostPart::Behold(_) => {
                unreachable!("the load check accepts only mana, life and counters")
            }
        });
    }
    list(&paid, "and")
}

impl Ctx {
    /// "An amount of {E} equal to that card's mana value" ([`CostPart::PayCountersFor`]), as the
    /// object of "pay".
    pub(in crate::render) fn counters_for(&mut self, kind: CounterKind, amount: Amount) -> String {
        let counters = counters(kind);
        format!("an amount of {counters} equal to {}", self.amount(amount))
    }

    /// "Pay an amount of {E} equal to its mana value".
    pub(super) fn pay_counters_for(&mut self, kind: CounterKind, amount: Amount) -> String {
        format!("pay {}", self.counters_for(kind, amount))
    }
}
