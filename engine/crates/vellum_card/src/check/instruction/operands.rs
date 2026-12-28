//! Whether every operand an instruction names can be read where the instruction is.

use super::{Checked, Scope, both};
use crate::effect::{Amount, Objects, Operands, Players, Recipients};
use crate::ids::Zone;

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

/// Whether a delayed ability can carry `player` ([`crate::effect::build::delay_with_player`]). The
/// card and the player take the two places of the ability's information, so one card of a graveyard
/// is all it carries beside a player.
pub(super) const fn beside_player(
    player: Option<Players>,
    object: Option<Objects>,
    carrying: Option<Amount>,
) -> bool {
    player.is_none()
        || matches!(
            (object, carrying),
            (Some(Objects::TriggeredOnIn(Zone::Graveyard)), None)
        )
}
