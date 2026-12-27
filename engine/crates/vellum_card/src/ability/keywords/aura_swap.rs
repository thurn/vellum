//! Aura swap ([CR 702.65a]): "Aura swap is an activated ability of some Aura cards. “Aura swap
//! [cost]” means “[Cost]: You may exchange this permanent with an Aura card in your hand.”"
//!
//! [CR 702.65a]: https://yawgatog.com/resources/magic-rules/#R70265a

use crate::cost::Cost;
use crate::effect::{Effect, KeywordEffect};
use crate::mana::ManaCost;

use super::{Ability, Behavior};

/// "You may exchange this permanent with an Aura card in your hand." (CR 702.65a)
static SWAP: Effect = Effect::Keyword(&KeywordEffect::AuraSwap);

impl Ability {
    /// Aura swap ([CR 702.65a]): "“Aura swap [cost]” means “[Cost]: You may exchange this
    /// permanent with an Aura card in your hand.”" It can be activated whenever its controller
    /// has priority. Arcanum Wings.
    ///
    /// [CR 702.65a]: https://yawgatog.com/resources/magic-rules/#R70265a
    pub const fn aura_swap(mana: ManaCost) -> Ability {
        Ability::activated(Cost::mana(mana)).effect(&SWAP)
    }

    /// Whether this is an aura swap ability ([`Ability::aura_swap`]).
    pub const fn is_aura_swap(&self) -> bool {
        matches!(
            self.body,
            Behavior::Data(Effect::Keyword(KeywordEffect::AuraSwap))
        )
    }
}
