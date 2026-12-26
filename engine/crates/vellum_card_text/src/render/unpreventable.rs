//! The instruction that deals damage that can't be prevented: "it deals 10 damage to that permanent
//! or player and the damage can't be prevented".

use super::Ctx;
use crate::effect::{Amount, Recipients};

impl Ctx {
    /// "It deals 10 damage to that permanent or player and the damage can't be prevented."
    pub(super) fn deal_unpreventable_damage(
        &mut self,
        to: Recipients,
        amount: Amount,
    ) -> Vec<String> {
        let mut clauses = self.deal_damage(to, amount);
        if let Some(last) = clauses.last_mut() {
            // The instruction before named "any target", which may be a player. The marks around
            // what names an object ([`Ctx::naming`]) are no ASCII characters.
            if let Some((_, to)) = last.rsplit_once(" damage to ")
                && to.chars().filter(char::is_ascii).eq("it".chars())
            {
                last.truncate(last.len() - to.len());
                last.push_str("that permanent or player");
            }
            last.push_str(" and the damage can't be prevented");
        }
        clauses
    }
}
