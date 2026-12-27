//! Whether every operand an instruction names can be read where the instruction is.

use super::{Checked, Scope, both};
use crate::effect::{Operands, Recipients};

impl Scope<'_> {
    pub(in crate::check) const fn operands(self, operands: Operands) -> Checked {
        let players = match operands.players {
            Some(players) => self.players(players),
            None => Ok(()),
        };
        let others = match operands.others {
            Some(players) => self.players(players),
            None => Ok(()),
        };
        let objects = match operands.objects {
            Some(objects) => self.objects(objects),
            None => Ok(()),
        };
        let to = match operands.to {
            Some(objects) => self.objects(objects),
            None => Ok(()),
        };
        let amount = match operands.amount {
            Some(amount) => self.amount(amount),
            None => Ok(()),
        };
        let size = match operands.size {
            Some(amount) => self.amount(amount),
            None => Ok(()),
        };
        let filter = match operands.filter {
            Some(filter) => self.filter(filter),
            None => Ok(()),
        };
        let filter = match operands.also {
            Some(also) => both(filter, self.filter(also)),
            None => filter,
        };
        let condition = match operands.condition {
            Some(condition) => self.condition(condition),
            None => Ok(()),
        };
        let mut parts = Ok(());
        let mut i = 0;
        while i < operands.parts.len() {
            let (to, amount) = &operands.parts[i];
            parts = both(
                parts,
                both(
                    self.operands(to.operands()),
                    // Each player dealt damage is "that player" in the amount they are dealt.
                    Scope {
                        for_a_player: self.for_a_player || matches!(to, Recipients::Players(_)),
                        ..self
                    }
                    .amount(amount),
                ),
            );
            i += 1;
        }
        both(
            both(both(players, others), parts),
            both(
                both(objects, to),
                both(both(both(amount, size), filter), condition),
            ),
        )
    }
}
