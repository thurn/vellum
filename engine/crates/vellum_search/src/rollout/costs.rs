//! The rollout policy's answers to a choice of costs ([`Purpose::CostChoice`]), to whether
//! and how to forage ([`Purpose::Forage`]) and to blight ([`Purpose::Blight`]).
//!
//! The default answers would blight before paying mana it has spare, and put the counters on
//! the first creature offered, which may be its best. Each answer reads only what the deciding
//! seat can see: the costs of the spell or ability it is casting, and its own creatures.
//!
//! [`Purpose::CostChoice`]: vellum_engine::card::Purpose::CostChoice
//! [`Purpose::Blight`]: vellum_engine::card::Purpose::Blight
//! [`Purpose::Forage`]: vellum_engine::card::Purpose::Forage

use crate::bounded::Quantity as _;
use vellum_engine::{Choice, Decision, Layout, Opt, UnsignedNumber as _};

use super::Pick;
use super::policy::Policy;

impl<L: Layout> Policy<'_, L> {
    /// The answer to a choice of costs: the first alternative of mana alone that is offered,
    /// which the engine offers only where the seat can pay it with the rest of the cost; else
    /// the first offered.
    pub(super) fn cost_choice(&self, d: &Decision<L>, pick: &mut Pick<'_, '_>) -> Choice {
        let alternatives = vellum_engine::cost_alternatives(self.obs.shown(), self.t);
        pick.choose_fixed(d, |c| match c.option() {
            Some(Opt::Number(n)) => {
                let only_mana = alternatives
                    .get(usize::from(n.to_u8_saturating()))
                    .is_some_and(|cost| cost.parts().is_empty());
                Some(i32::from(only_mana))
            }
            _ => None,
        })
    }

    /// The creature to blight: the one that survives the counters with the least power, then
    /// a token, then the one with the least power.
    pub(super) fn blight(&self, d: &Decision<L>, pick: &mut Pick<'_, '_>) -> Choice {
        let counters = i64::from(d.prompt.count.max(1));
        pick.choose_fixed(d, |c| {
            let slot = c.object()?;
            let derived = self.obs.derived(slot);
            let power = derived.power.quantity_i64().clamp(-100, 100);
            let survives = derived.toughness.quantity_i64() > counters;
            let token = self.obs.object(slot).is_token();
            let rank = if survives { 2 } else { i64::from(token) };
            Some(i32::try_from(rank * 1000 - power).unwrap_or(0))
        })
    }
}

/// Whether and how to forage: by exiling cards of the graveyard where that is offered, which
/// keeps the Food, else by sacrificing a Food, and declining only when neither is offered.
pub(super) fn forage<L: Layout>(d: &Decision<L>, pick: &mut Pick<'_, '_>) -> Choice {
    pick.choose_fixed(d, |c| match c.option() {
        Some(Opt::Number(n)) => Some(if n.to_u8_saturating() == 0 { 2 } else { 1 }),
        Some(Opt::Done) => Some(0),
        _ => None,
    })
}

/// Whether and how to pay "you may discard a card or pay {2}": the mana where it is offered,
/// which keeps the card, else the first way offered.
pub(super) fn may_pay_either<L: Layout>(d: &Decision<L>, pick: &mut Pick<'_, '_>) -> Choice {
    pick.choose_fixed(d, |c| match c.option() {
        Some(Opt::Number(way)) => Some(1 + way.quantity()),
        _ => Some(0),
    })
}
