//! Constructors for triggers on tapping a permanent for mana ([`ManaEvent::TappedForMana`]) and
//! on its mana abilities resolving ([`ManaEvent::AbilityResolves`]).

use super::{Subject, Trigger, TriggerEvent};
use crate::effect::Players;

/// What [`TriggerEvent::Mana`] holds: mana spent, and mana abilities used.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ManaEvent {
    /// "Whenever [whose] expend N" ([CR 700.14]): "A player expends N if they pay a cost to
    /// cast a spell and the amount of mana that player spent this turn to cast spells prior
    /// to paying that cost was less than N and became at least N after paying that cost."
    /// N is 1 or more (the card check refuses 0). The player is the one who spent the mana;
    /// the subject is [`Subject::A`] of [`Filter::Any`]. Bark-Knuckle Boxer's and Junkblade
    /// Bruiser's "whenever you expend 4".
    ///
    /// [CR 700.14]: https://yawgatog.com/resources/magic-rules/#R70014
    Expends(u8),
    /// "Whenever [whose] cast a spell or activate an ability, if mana from a [subtype] was spent to
    /// cast it or activate it" ([`Trigger::pays_with_mana_from`]).
    PaidFromSubtype(crate::Subtype),
    /// "Whenever [whose] activate an ability that isn't a mana ability by spending N or more mana to
    /// activate it" ([`Trigger::activates_spending`]).
    ActivatesSpending(u8),
    /// "Whenever [whose] tap(s) [subject] for mana"
    /// ([CR 106.12a](https://yawgatog.com/resources/magic-rules/#R10612a),
    /// [CR 605.5a](https://yawgatog.com/resources/magic-rules/#R6055a)): a triggered ability
    /// that uses the stack and triggers when a `{T}` mana ability of `subject` resolves and
    /// produces mana (Manabarbs, Burning Earth, Zhur-Taa Druid). The player is the activator,
    /// and the object is the permanent tapped for mana.
    TappedForMana,
    /// "Whenever a mana ability of [subject] resolves" ([`Trigger::mana_ability_resolves`]): an
    /// activated mana ability of the permanent, with {T} in its cost or not ([CR 605.3b]), or a
    /// triggered one ([CR 605.4a]): "it resolves immediately after the mana ability that triggered
    /// it, without waiting for priority." The constructor says what the trigger keeps.
    ///
    /// [CR 605.3b]: https://yawgatog.com/resources/magic-rules/#R6053b
    /// [CR 605.4a]: https://yawgatog.com/resources/magic-rules/#R6054a
    AbilityResolves,
}

impl Trigger {
    /// "Whenever [whose] activate an ability that isn't a mana ability by spending `n` or more mana
    /// to activate it" ([`ManaEvent::ActivatesSpending`]), with `n` 1 or more (the card check
    /// refuses 0). "That ability" is [`crate::Objects::TriggeredOn`]. Dynaheir, Invoker Adept.
    ///
    /// It triggers as the ability becomes activated, once its whole cost is paid ([CR 602.2b],
    /// [CR 601.2h]), and counts the mana that was spent on it: the mana announced for {X} with the
    /// rest, and neither what a reduction took off nor what was paid with life or by tapping
    /// permanents. Mana spent on a mana ability that helped to pay was not spent to activate this
    /// ability. A copy of an ability isn't activated ([CR 707.10]).
    ///
    /// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
    /// [CR 602.2b]: https://yawgatog.com/resources/magic-rules/#R6022b
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    pub const fn activates_spending(whose: Players, n: u8) -> Trigger {
        Trigger::of(
            TriggerEvent::Mana(ManaEvent::ActivatesSpending(n)),
            Subject::A(crate::Filter::Any),
        )
        .whose(whose)
    }

    /// "Whenever [whose] tap(s) [subject] for mana" ([`ManaEvent::TappedForMana`]): a
    /// non-mana triggered ability that triggers when a `{T}` mana ability of `subject` resolves
    /// and produces mana ([CR 106.12a](https://yawgatog.com/resources/magic-rules/#R10612a),
    /// [CR 605.5a](https://yawgatog.com/resources/magic-rules/#R6055a)).
    ///
    /// Used by Manabarbs ("Whenever a player taps a land for mana"), Burning Earth ("Whenever a
    /// player taps a nonbasic land for mana"), and Zhur-Taa Druid ("Whenever you tap this
    /// creature for mana").
    pub const fn tapped_for_mana(subject: Subject, whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::Mana(ManaEvent::TappedForMana), subject).whose(whose)
    }

    /// "Whenever a mana ability of [subject] resolves" ([`ManaEvent::AbilityResolves`]).
    /// An ability that makes no mana still resolves. The trigger is no mana ability itself, because
    /// it adds none (see CR 605.1b), so it uses the stack. The object is the permanent and the
    /// amount how much mana its ability produced, "the amount of mana this creature produced"
    /// ([`crate::Amount::Carried`]), after any effect that multiplies it, and without what the
    /// mana abilities of other permanents added. Tyvar the Bellicose.
    pub const fn mana_ability_resolves(subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::Mana(ManaEvent::AbilityResolves), subject)
    }
}
