//! One template per [`AnteEffect`]: the instructions of a game played for ante.

use super::Ctx;
use crate::effect::{AnteEffect, Effect, KeywordEffect, Objects, Players};

/// Whether the first two instructions each give a card another owner, which one sentence says:
/// "that player owns this card and you own the other exiled card".
pub(super) const fn both_own(effects: &[Effect]) -> bool {
    matches!(
        effects,
        [
            Effect::Keyword(KeywordEffect::Ante(AnteEffect::BecomeOwner { .. })),
            Effect::Keyword(KeywordEffect::Ante(AnteEffect::BecomeOwner { .. })),
            ..
        ]
    )
}

impl Ctx {
    /// "Each player antes the top card of their library", "ante this artifact", "put all other
    /// cards you own from the ante into your graveyard", "you own target card in the ante", and
    /// "exchange that card with the top card of your library".
    pub(super) fn ante_effect(&mut self, effect: &AnteEffect) -> String {
        match *effect {
            AnteEffect::Ante(objects) => {
                let Objects::LibraryTop { players, .. } = objects else {
                    return self.acts(("ante", "antes"), objects, "");
                };
                let clause = self.clause(*players, ("ante", "antes"), |c| c.objects(objects));
                self.plural = self.is_plural(objects);
                clause
            }
            AnteEffect::ReturnFromAnte { .. } => self.clause(Players::You, ("put", "puts"), |_| {
                "all other cards you own from the ante into your graveyard".to_owned()
            }),
            AnteEffect::BecomeOwner { player, cards } => {
                self.stated(player, ("own", "owns"), |c| c.objects(cards))
            }
            AnteEffect::ExchangeWithLibraryTop(card) => {
                self.clause(Players::You, ("exchange", "exchanges"), |c| {
                    let card = match card {
                        Objects::Target(_) => "that card".to_owned(),
                        _ => c.objects(card),
                    };
                    format!("{card} with the top card of your library")
                })
            }
        }
    }
}
