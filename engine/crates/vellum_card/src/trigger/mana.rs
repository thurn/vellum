//! Constructors for triggers on tapping a permanent for mana ([`TriggerEvent::TappedForMana`]) and
//! on its mana abilities resolving ([`TriggerEvent::ManaAbilityResolves`]).

use super::{Subject, Trigger, TriggerEvent};
use crate::effect::Players;

impl Trigger {
    /// "Whenever [whose] tap(s) [subject] for mana" ([`TriggerEvent::TappedForMana`]): a
    /// non-mana triggered ability that triggers when a `{T}` mana ability of `subject` resolves
    /// and produces mana ([CR 106.12a](https://yawgatog.com/resources/magic-rules/#R10612a),
    /// [CR 605.5a](https://yawgatog.com/resources/magic-rules/#R6055a)).
    ///
    /// Used by Manabarbs ("Whenever a player taps a land for mana"), Burning Earth ("Whenever a
    /// player taps a nonbasic land for mana"), and Zhur-Taa Druid ("Whenever you tap this
    /// creature for mana").
    pub const fn tapped_for_mana(subject: Subject, whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::TappedForMana, subject).whose(whose)
    }

    /// "Whenever a mana ability of [subject] resolves" ([`TriggerEvent::ManaAbilityResolves`]).
    /// An ability that makes no mana still resolves. The trigger is no mana ability itself, because
    /// it adds none (see CR 605.1b), so it uses the stack. The object is the permanent and the
    /// amount how much mana its ability produced, "the amount of mana this creature produced"
    /// ([`crate::Amount::Carried`]), after any effect that multiplies it, and without what the
    /// mana abilities of other permanents added. Tyvar the Bellicose.
    pub const fn mana_ability_resolves(subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::ManaAbilityResolves, subject)
    }
}
