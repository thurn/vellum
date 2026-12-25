//! The rollout policy's answer to which card to copy and cast ([`Purpose::CardToCopy`]).
//!
//! [`Purpose::CardToCopy`]: vellum_engine::card::Purpose::CardToCopy

use vellum_engine::{Choice, Decision, Layout, Opt, UnsignedNumber as _};

use super::Pick;
use super::policy::Policy;

impl<L: Layout> Policy<'_, L> {
    /// The most valuable of the cards whose mana value our untapped mana sources could pay, since
    /// the copy is cast now or never and its name can't be chosen again. A card we can't pay for
    /// is worth nothing now, so the first of those is chosen only if we can pay for none.
    #[cold]
    #[inline(never)]
    #[allow(
        clippy::disallowed_methods,
        reason = "reads a card that is no object of the game yet"
    )]
    pub(super) fn card_to_copy(&self, d: &Decision<L>, pick: &mut Pick<'_, '_>) -> Choice {
        let sources = self.untapped_mana_sources(self.me);
        pick.choose(d, |c| {
            let Some(Opt::Number(n)) = c.option() else {
                return None;
            };
            let (card, def) = self.t.token_choice::<L::Card>(n.to_u8_saturating())?;
            let payable = usize::from(def.front().cost.mana_value()) <= sources;
            Some(if payable {
                1 + i32::from(self.values.get(card).value).max(0)
            } else {
                0
            })
        })
    }
}
