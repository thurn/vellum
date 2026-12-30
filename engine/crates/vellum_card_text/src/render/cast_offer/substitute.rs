//! The offer to cast a card for something other than its mana cost ([`CastSubstitute`]).

use super::super::Ctx;
use crate::effect::{CastSubstitute, Objects, Players};

impl Ctx {
    /// "You may cast [card] by discarding a card rather than paying its mana cost.", or "you may
    /// cast a spell with suspend from your hand. If you do, pay its suspend cost rather than its
    /// mana cost."
    pub(in crate::render) fn cast_by(
        &mut self,
        player: Players,
        card: Objects,
        instead: CastSubstitute,
    ) -> Vec<String> {
        self.may = true;
        match instead {
            CastSubstitute::DiscardACard => {
                vec![self.clause(player, ("cast", "casts"), |c| {
                    let cast = c.spell_offered(card, None);
                    format!("{cast} by discarding a card rather than paying its mana cost")
                })]
            }
            CastSubstitute::SuspendCost => {
                let cast = self.clause(player, ("cast", "casts"), |c| {
                    c.spell_offered(card, None)
                        .replacen("a spell", "a spell with suspend", 1)
                });
                let paid = self.clause(player, ("pay", "pays"), |_| {
                    "its suspend cost rather than its mana cost".to_owned()
                });
                let paid = paid.strip_prefix("you may ").unwrap_or(&paid).to_owned();
                vec![format!("{cast}. If you do, {paid}")]
            }
        }
    }
}
