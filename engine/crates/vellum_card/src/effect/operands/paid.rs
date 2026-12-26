//! Whether an instruction, or one it holds, reads what a cost took.

use crate::effect::{Branches, Effect};

impl Effect {
    /// Whether it reads what a cost of its spell or ability took ([`Objects::Paid`]), which
    /// the engine does not keep: a card table refuses the definition.
    pub const fn names_paid(&self) -> bool {
        if self.operands().names_paid() {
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
