//! What [`Effect::ModifyByChoice`](super::Effect::ModifyByChoice) holds: a continuous effect
//! whose one modification is chosen as the effect is applied.

use super::Objects;
use crate::continuous::{Duration, Modification};

/// "[Objects] gain your choice of [keyword] or [keyword] [duration]": the controller chooses
/// one as the effect is applied
/// ([CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)): "If an effect of a
/// spell or ability offers any choices other than choices already made as part of casting
/// the spell, activating the ability, or otherwise putting the spell or ability on the
/// stack, the player announces these while applying the effect." Each choice is a
/// [`Modification::AddKeywords`] of one keyword.
#[derive(Clone, Copy, Debug)]
pub struct ByChoice {
    pub objects: Objects,
    pub choices: &'static [Modification],
    pub duration: Duration,
}
