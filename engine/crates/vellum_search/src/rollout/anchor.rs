//! The rollout policy's answer to a choice of anchor word ([`Purpose::Anchor`]): any of them. The
//! abilities after the words are what the permanent is for, and which one is better is for the
//! search above the rollout to find, so the rollouts play each.
//!
//! [`Purpose::Anchor`]: vellum_engine::card::Purpose::Anchor

use vellum_engine::rng::SplitMix64;
use vellum_engine::{Choice, Decision, Layout, Observation};

use super::Pick;

/// One of the words at random: a draw of a softmax rollout's own numbers, or else of the turn
/// and the cards left in the chooser's library, which differ between the moments a search asks.
pub(super) fn choose<L: Layout>(
    obs: Observation<'_, L>,
    d: &Decision<L>,
    pick: &mut Pick<'_, '_>,
) -> Choice {
    let words = u64::try_from(d.len()).expect("a few words");
    let at = if let Pick::Soft(soft) = pick {
        soft.rng.below(words)
    } else {
        let library = u64::try_from(obs.library(d.player).len()).unwrap_or(0);
        let turn = u64::from(obs.shown().turn().number());
        SplitMix64::new((turn << 32) | library).below(words)
    };
    pick.fixed(d, Choice::at(usize::try_from(at).expect("a few words")))
}
