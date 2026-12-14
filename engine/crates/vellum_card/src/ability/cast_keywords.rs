//! The keywords whose abilities read what was paid as a spell was cast: extort, which pays
//! as its controller casts a spell, and squad's entering half, which counts the payments of
//! squad's cost.

use super::{Ability, Behavior};
use crate::effect::{Amount, Comparison, Condition, Effect, Objects, Players};
use crate::filter::Filter;
use crate::mana::mana;
use crate::trigger::Trigger;

/// Extort's trigger: "Whenever you cast a spell".
static EXTORT_TRIGGER: Trigger = Trigger::casts(Players::You, Filter::Any);

/// Extort's payoff: "you may pay {W/B}. If you do, each opponent loses 1 life and you gain life
/// equal to the total life lost this way."
static EXTORT_EFFECT: Effect = Effect::Sequence(&[
    Effect::MayPay {
        player: Players::You,
        cost: crate::Cost::mana(mana("{W/B}")),
    },
    Effect::If {
        condition: Condition::Did,
        then: &crate::phrases::drain_each_opponent(1),
        otherwise: None,
    },
]);

/// Squad's intervening "if": "if its squad cost was paid", at least once.
static SQUAD_PAID: Condition =
    Condition::Compare(Amount::TimesKicked, Comparison::AtLeast, Amount::Fixed(1));

/// Squad's copies: "create a token that's a copy of it for each time its squad cost was paid".
static SQUAD_COPIES: Effect = Effect::CreateCopies {
    player: Players::You,
    of: Objects::This,
    count: Amount::TimesKicked,
    except: None,
    arrival: crate::Arrival::NONE,
};

impl Ability {
    /// Extort ([CR 702.101a]): "“Extort” means “Whenever you cast a spell, you may pay {W/B}.
    /// If you do, each opponent loses 1 life and you gain life equal to the total life lost
    /// this way.”" Each instance triggers separately ([CR 702.101b]): "If a permanent has
    /// multiple instances of extort, each triggers separately." It targets nothing, and it
    /// resolves before the spell that triggered it. Syndic of Tithes, Basilica Screecher and
    /// Blind Obedience have it.
    ///
    /// [CR 702.101a]: https://yawgatog.com/resources/magic-rules/#R702101a
    /// [CR 702.101b]: https://yawgatog.com/resources/magic-rules/#R702101b
    pub const EXTORT: Ability = Ability::triggered(&EXTORT_TRIGGER).effect(&EXTORT_EFFECT);

    /// Squad's second ability ([CR 702.157a]): "When this creature enters, if its squad cost
    /// was paid, create a token that’s a copy of it for each time its squad cost was paid."
    /// The face lists [`crate::CastingOption::squad`] with the squad cost too. The count is the
    /// one the creature remembers from its spell ([`Amount::TimesKicked`]); a token copy was
    /// not cast and remembers none, so its own squad ability makes nothing. Powder Ganger and
    /// Galadhrim Brigade have it.
    ///
    /// [CR 702.157a]: https://yawgatog.com/resources/magic-rules/#R702157a
    pub const SQUAD: Ability = Ability::triggered(&Trigger::ENTERS)
        .only_if(&SQUAD_PAID)
        .effect(&SQUAD_COPIES);

    /// Whether this is [`Ability::EXTORT`]: its effect is extort's.
    pub fn is_extort(&self) -> bool {
        matches!(self.body(), Behavior::Data(effect)
            if std::ptr::eq(effect, &raw const EXTORT_EFFECT))
    }

    /// Whether this is [`Ability::SQUAD`], which the face's "Squad [cost]" line says.
    pub fn is_squad(&self) -> bool {
        matches!(self.body(), Behavior::Data(effect)
            if std::ptr::eq(effect, &raw const SQUAD_COPIES))
    }
}
