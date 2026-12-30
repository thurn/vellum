//! The full rules of the variants of [`Governed`](super::Governed) about activating loyalty
//! abilities, one section for each variant. The module holds no code: the variants' doc comments
//! link here so that the enum stays short.
//!
//! # `LoyaltyCosts`
//!
//! "Loyalty abilities cost an additional [+N]."
//!
//! "Planeswalkers' loyalty abilities you activate cost an additional [+N] to activate." The number
//! is combined with the printed loyalty cost into one change ([CR 606.4], [CR 606.5]). Made with
//! [`When::AsUsual`]. Carth the Lion says it.
//!
//! # `ExtraLoyaltyActivations`
//!
//! This many more loyalty activations.
//!
//! "For each planeswalker you control, you may activate one of its loyalty abilities once this turn
//! as though none of its loyalty abilities have been activated this turn.": that many exceptions,
//! for each planeswalker, to "only if no player has previously activated a loyalty ability of that
//! permanent that turn" ([CR 606.3]). The timing and the loyalty cost still apply. It changes the
//! rules of the game for its player rather than anything about the planeswalkers, so it covers one
//! that comes under their control later in the turn ([CR 611.2c]). Each effect adds its number, so
//! two that each add one let a planeswalker be activated three times. They also add to a
//! planeswalker that may be activated twice ([`PermanentRule::ActivateLoyaltyTwice`]). Each player
//! has their own extra activations of each planeswalker, and one that leaves and returns is a new
//! object with none of them used ([CR 400.7]). Made with [`When::AsUsual`]. The Chain Veil says
//! it.
//!
//! [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
//! [CR 606.3]: https://yawgatog.com/resources/magic-rules/#R6063
//! [CR 606.4]: https://yawgatog.com/resources/magic-rules/#R6064
//! [CR 606.5]: https://yawgatog.com/resources/magic-rules/#R6065
//! [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
//! [`PermanentRule::ActivateLoyaltyTwice`]: super::PermanentRule::ActivateLoyaltyTwice
//! [`When::AsUsual`]: super::When::AsUsual
//!
//! # `ActivateLoyaltyAbilities`
//!
//! Activating the loyalty abilities of these permanents, or of a [`Group`].
//!
//! # `ExtraPowerUpActivations`
//!
//! Each power-up ability of a permanent you control can be activated this many more times (see CR
//! 702.193a).
//!
//! # `ExtraDevotion`
//!
//! "Your devotion to each color and each combination of colors is increased by N" (see CR 700.5).
#[cfg(doc)]
use super::Group;
