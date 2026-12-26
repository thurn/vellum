//! Whether an instruction, or one it holds, reads what a cost took.

use crate::effect::{Amount, Branches, Effect};
use crate::filter::Filter;

impl Effect {
    /// Whether it reads what a cost of its spell or ability took ([`Objects::Paid`]), which
    /// the engine does not keep: a card table refuses the definition.
    pub const fn names_paid(&self) -> bool {
        if self.operands().names_paid() || modifications_name_paid(self) || arrival_names_paid(self)
        {
            return true;
        }
        match self.branches() {
            Branches::Sequence(effects) | Branches::OneOf(effects) => {
                let mut i = 0;
                while i < effects.len() {
                    if effects[i].names_paid() {
                        return true;
                    }
                    i += 1;
                }
                false
            }
            Branches::If {
                condition,
                then,
                otherwise,
            } => {
                condition.names_paid()
                    || then.names_paid()
                    || match otherwise {
                        Some(otherwise) => otherwise.names_paid(),
                        None => false,
                    }
            }
            Branches::Repeat {
                body,
                condition,
                action,
                times,
            } => {
                body.names_paid()
                    || match times {
                        Some(times) => times.names_paid(),
                        None => false,
                    }
                    || match condition {
                        Some(condition) => condition.names_paid(),
                        None => false,
                    }
                    || match action {
                        Some(action) => action.names_paid(),
                        None => false,
                    }
            }
            Branches::May(effect)
            | Branches::Unless(effect, _)
            | Branches::ForEachPlayer(effect)
            | Branches::ForEachObject(effect)
            | Branches::Within(effect) => effect.names_paid(),
            Branches::Table(zero_or_less, rows) => {
                if Effect::Sequence(zero_or_less).names_paid() {
                    return true;
                }
                let mut row = 0;
                while row < rows.len() {
                    if Effect::Sequence(rows[row].effect).names_paid() {
                        return true;
                    }
                    row += 1;
                }
                false
            }
            Branches::Flips([won, lost, all]) => {
                won.names_paid() || lost.names_paid() || all.names_paid()
            }
            Branches::Single => {
                if let Effect::Reflexive {
                    condition: Some(condition),
                    ..
                } = self
                {
                    condition.names_paid()
                } else {
                    false
                }
            }
        }
    }
}

/// Whether an amount of power or toughness that a layer modification of `effect` sets or adds reads
/// what a cost took: "gets +X/+0 until end of turn, where X is the sacrificed creature's power".
const fn modifications_name_paid(effect: &Effect) -> bool {
    let modifications = effect.modifications();
    let mut i = 0;
    while i < modifications.len() {
        if let Some((power, toughness)) = modifications[i].pt_amounts()
            && (amount_names_paid(power) || amount_names_paid(toughness))
        {
            return true;
        }
        i += 1;
    }
    false
}

/// Whether the number of a counter that `effect` has a permanent or a token arrive with reads what
/// a cost took.
const fn arrival_names_paid(effect: &Effect) -> bool {
    let counters = effect.arrival_counters();
    let mut i = 0;
    while i < counters.len() {
        if counters[i].1.names_paid() {
            return true;
        }
        i += 1;
    }
    false
}

const fn amount_names_paid(amount: Option<&Amount>) -> bool {
    match amount {
        Some(amount) => amount.names_paid(),
        None => false,
    }
}

/// Whether `filter`, if there is one, reads what a cost took.
pub(in crate::effect) const fn filter_names_paid(filter: Option<&Filter>) -> bool {
    match filter {
        Some(filter) => {
            filter.shares_a_paid_type()
                || match filter.reads_amount() {
                    Some(amount) => amount.names_paid(),
                    None => false,
                }
        }
        None => false,
    }
}
