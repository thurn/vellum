//! Champion ([CR 702.72a]): two linked triggered abilities, one for this permanent entering and
//! one for it leaving the battlefield. The effect of the first is
//! [`KeywordEffect::Champion`], and that of the second is a static of this file, which the
//! renderer recognizes by its address.
//!
//! [CR 702.72a]: https://yawgatog.com/resources/magic-rules/#R70272a

use crate::effect::build::{exiled_with_this, return_to_battlefield};
use crate::effect::{Effect, KeywordEffect};
use crate::filter::Filter;
use crate::trigger::{Trigger, TriggerEvent};
use crate::{Ability, Behavior};

/// The second ability's effect, "return the exiled card to the battlefield under its owner's
/// control".
static RETURN_THE_EXILED_CARD: Effect = return_to_battlefield(exiled_with_this());

impl Ability {
    /// Champion's first ability ([CR 702.72a]): "When this permanent enters, sacrifice it unless
    /// you exile another [object] you control". `effect` is the [`KeywordEffect::Champion`] that
    /// says what may be exiled. A `const fn` cannot make a static from its arguments, so the card
    /// writes it out, as `Effect::Keyword(&KeywordEffect::Champion { filter: &GOBLIN_OR_SHAMAN })`.
    /// [`Ability::champion_return`] must follow it on the face, and the keyword line of this one
    /// says both. Lightning Crafter, Supreme Exemplar and Unstoppable Ash have it.
    ///
    /// [CR 702.72a]: https://yawgatog.com/resources/magic-rules/#R70272a
    pub const fn champion(effect: &'static Effect) -> Ability {
        assert!(
            matches!(effect, Effect::Keyword(KeywordEffect::Champion { .. })),
            "champion takes a KeywordEffect::Champion"
        );
        Ability::triggered(&Trigger::ENTERS).effect(effect)
    }

    /// Champion's second ability ([CR 702.72a]): "When this permanent leaves the battlefield,
    /// return the exiled card to the battlefield under its owner's control". It is linked to
    /// [`Ability::champion`] ([CR 702.72b]), which it follows and whose keyword line says it.
    ///
    /// [CR 702.72a]: https://yawgatog.com/resources/magic-rules/#R70272a
    /// [CR 702.72b]: https://yawgatog.com/resources/magic-rules/#R70272b
    pub const fn champion_return() -> Ability {
        Ability::triggered(&Trigger::LEAVES)
            .effect(&RETURN_THE_EXILED_CARD)
            .in_paragraph_before()
    }

    /// What champion's first ability ([`Ability::champion`]) may exile, "Goblin or Shaman", or
    /// `None` for any other ability.
    pub fn championed(&self) -> Option<Filter> {
        let Behavior::Data(Effect::Keyword(KeywordEffect::Champion { filter })) = self.body()
        else {
            return None;
        };
        (self.trigger())
            .is_some_and(|trigger| trigger.is_this(TriggerEvent::Enters))
            .then_some(**filter)
    }

    /// Whether this ability is champion's first ability ([`Ability::champion`]).
    pub fn is_champion(&self) -> bool {
        self.championed().is_some()
    }

    /// Whether this ability is champion's second ability ([`Ability::champion_return`]).
    pub fn is_champion_return(&self) -> bool {
        matches!(self.body(), Behavior::Data(effect) if std::ptr::eq(effect, &raw const RETURN_THE_EXILED_CARD))
    }
}
