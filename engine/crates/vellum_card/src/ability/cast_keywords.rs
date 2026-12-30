//! The keywords whose abilities read what was paid as a spell was cast, or copy it as it is
//! cast: extort, which pays as its controller casts a spell, squad's entering half, which counts
//! the payments of squad's cost, and demonstrate, whose copies go to its caster and an
//! opponent.

use super::{Ability, Behavior};
use crate::continuous::ChosenKind;
use crate::effect::build::{choose_value, copy_spell, copy_spell_for};
use crate::effect::{Amount, Comparison, Condition, Effect, Objects, PaidAmount, Players};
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
static SQUAD_PAID: Condition = Condition::Compare(
    Amount::Paid(PaidAmount::TimesKicked),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

/// Squad's copies: "create a token that's a copy of it for each time its squad cost was paid".
static SQUAD_COPIES: Effect = Effect::CreateCopies {
    player: Players::You,
    of: Objects::This,
    count: Amount::Paid(PaidAmount::TimesKicked),
    except: None,
    arrival: &crate::Arrival::NONE,
};

/// Demonstrate's copies: "you may copy it and you may choose new targets for the copy. If you
/// copy the spell, choose an opponent. That player copies the spell and may choose new targets
/// for that copy." The opponent's copy is put on the stack last, so it resolves first.
static DEMONSTRATE_COPIES: Effect = Effect::May {
    player: Players::You,
    effect: &Effect::Sequence(&[
        copy_spell(Objects::This),
        choose_value(Players::You, ChosenKind::Opponent),
        copy_spell_for(Players::Chosen, Objects::This),
    ]),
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
    /// one the creature remembers from its spell ([`PaidAmount::TimesKicked`]); a token copy was
    /// not cast and remembers none, so its own squad ability makes nothing. Powder Ganger and
    /// Galadhrim Brigade have it.
    ///
    /// [CR 702.157a]: https://yawgatog.com/resources/magic-rules/#R702157a
    pub const SQUAD: Ability = Ability::triggered(&Trigger::ENTERS)
        .only_if(&SQUAD_PAID)
        .effect(&SQUAD_COPIES);

    /// Demonstrate ([CR 702.144a]): "“Demonstrate” means “When you cast this spell, you may copy
    /// it and you may choose new targets for the copy. If you copy the spell, choose an
    /// opponent. That player copies the spell and may choose new targets for that copy.”" It
    /// works on the stack. The opponent is chosen, not targeted, and is asked nothing when there
    /// is only one. Its copy is that player's, who chooses its targets, and it resolves first,
    /// then the caster's copy, then the spell. Excavation Technique and Healing Technique have
    /// it.
    ///
    /// [CR 702.144a]: https://yawgatog.com/resources/magic-rules/#R702144a
    pub const DEMONSTRATE: Ability = Ability::triggered(&Trigger::CAST)
        .on_the_stack()
        .effect(&DEMONSTRATE_COPIES);

    /// Whether this is [`Ability::DEMONSTRATE`], whose line is the keyword alone.
    pub fn is_demonstrate(&self) -> bool {
        matches!(self.body(), Behavior::Data(effect)
            if std::ptr::eq(effect, &raw const DEMONSTRATE_COPIES))
    }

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
