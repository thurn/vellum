//! Constructors of the triggers on what happens to a permanent: it is destroyed, becomes tapped,
//! changes control or becomes attached, or matches a state.

use super::{Subject, Trigger, TriggerEvent};
use crate::effect::{Condition, Players};
use crate::filter::Filter;

impl Trigger {
    /// "Whenever [subject] is destroyed" ([`TriggerEvent::Destroyed`]).
    pub const fn destroyed(subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::Destroyed, subject)
    }

    /// "Whenever [filter] is destroyed by a spell or ability an opponent controls."
    pub const fn destroyed_by_opponent_spell_or_ability(filter: Filter) -> Trigger {
        Trigger::of(
            TriggerEvent::DestroyedByOpponentSpellOrAbility,
            Subject::A(filter),
        )
    }

    /// "When [filter] [condition]", a per-permanent state trigger (CR 603.8).
    pub const fn permanent_state(
        filter: &'static Filter,
        condition: &'static Condition,
    ) -> Trigger {
        Trigger::of(
            TriggerEvent::PermanentState { filter, condition },
            Subject::A(Filter::Any),
        )
    }

    /// "Whenever [subject] becomes tapped" ([`TriggerEvent::BecomesTapped`]), as on Magda,
    /// Brazen Outlaw and Fallowsage.
    pub const fn becomes_tapped(subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::BecomesTapped, subject)
    }

    /// "Whenever [subject] becomes tapped, if it isn't being declared as an attacker"
    /// ([`TriggerEvent::BecomesTappedNotAttacking`]), as on Verity Circle: every tap but the one
    /// that declaring a creature as an attacker makes ([CR 508.1f]): "The active player taps the
    /// chosen creatures. Tapping a creature when it's declared as an attacker isn't a cost;
    /// attacking simply causes creatures to become tapped." A creature that attacks already and is
    /// tapped by something else counts. The "if" is part of the event, because nothing later
    /// changes why the creature became tapped.
    ///
    /// [CR 508.1f]: https://yawgatog.com/resources/magic-rules/#R5081f
    pub const fn becomes_tapped_not_attacking(subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::BecomesTappedNotAttacking, subject)
    }

    /// "Whenever [whose] tap(s) an untapped [subject]" ([`TriggerEvent::Taps`]), as on Icewrought
    /// Sentry and Solitary Sanctuary. The subject leaves "untapped" out, because it is matched just
    /// after the permanent turned ([CR 701.26a]): "Only untapped permanents can be tapped."
    ///
    /// [CR 701.26a]: https://yawgatog.com/resources/magic-rules/#R70126a
    pub const fn taps(whose: Players, subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::Taps, subject).whose(whose)
    }

    /// "Whenever [subject] becomes untapped" ([`TriggerEvent::BecomesUntapped`]), as on Pain
    /// Seer and Hollowsage.
    pub const fn becomes_untapped(subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::BecomesUntapped, subject)
    }

    /// "Whenever you untap one or more [permanents] during your untap step"
    /// ([`TriggerEvent::UntapsInUntapStep`]), as on The Millennium Calendar.
    pub const fn you_untap_in_untap_step(permanents: Filter) -> Trigger {
        Trigger::of(TriggerEvent::UntapsInUntapStep, Subject::A(permanents))
            .whose(Players::You)
            .batched()
    }

    /// "Whenever one or more [permanents] die", for an effect that reads "the total power of
    /// those creatures" ([`TriggerEvent::DiesTotalingPower`]), as on The Skullspore Nexus.
    pub const fn dies_totaling_power(permanents: Filter) -> Trigger {
        Trigger::of(TriggerEvent::DiesTotalingPower, Subject::A(permanents)).batched()
    }

    /// "Whenever [gains] gains control of [subject] from [from]" (Zidane, Tantalus Thief's
    /// "Whenever an opponent gains control of a permanent from you"), or with any player
    /// gaining it, "when [from] lose control of [subject]" (Stolen Uniform's "When you lose
    /// control of that Equipment this turn"). It triggers once for each permanent
    /// ([CR 603.2c]): "An ability triggers only once each time its trigger event occurs.
    /// However, it can trigger repeatedly if one event contains multiple occurrences." The end
    /// of an effect that gave a player control is such a change. A permanent that leaves the
    /// battlefield is none, and the ability looks back in time ([CR 603.10d]): "Abilities that
    /// trigger when a player loses control of an object or when a player’s opponent gains
    /// control of an object from that player look back in time." So "you" is the player who
    /// controlled the source of the ability before the change.
    ///
    /// With [`Players::You`] as `gains` it is "when you gain control of [subject] from
    /// [from]", which does not look back: "you" is the player who gained control, and `from`
    /// is read for them. Risky Move's "from another player" is [`Players::EachOpponent`].
    ///
    /// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
    /// [CR 603.10d]: https://yawgatog.com/resources/magic-rules/#R60310d
    pub const fn control_changes(subject: Subject, gains: Players, from: Players) -> Trigger {
        Trigger::of(TriggerEvent::ControlChanges { from }, subject).whose(gains)
    }

    /// "Whenever [subject] becomes unattached from a permanent".
    pub const fn becomes_unattached(subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::BecomesUnattached, subject)
    }

    /// "Whenever [subject] becomes attached to [to]" ([`TriggerEvent::BecomesAttached`]), as
    /// Assimilation Aegis's "Whenever this Equipment becomes attached to a creature" says.
    pub const fn becomes_attached(subject: Subject, to: &'static Filter) -> Trigger {
        let event = TriggerEvent::BecomesAttached {
            to,
            no_greater_mana_value: false,
        };
        Trigger::of(event, subject)
    }

    /// "When this enters attached to [host]" ([`TriggerEvent::EntersAttached`]).
    pub const fn this_enters_attached(host: &'static Filter) -> Trigger {
        Trigger::of(TriggerEvent::EntersAttached(host), Subject::This)
    }

    /// "Whenever [subject] becomes attached to [to] with mana value less than or equal to that
    /// [subject]'s mana value" ([`TriggerEvent::BecomesAttached`]), as on Eriette, the Beguiler.
    pub const fn becomes_attached_to_no_greater(subject: Subject, to: &'static Filter) -> Trigger {
        let event = TriggerEvent::BecomesAttached {
            to,
            no_greater_mana_value: true,
        };
        Trigger::of(event, subject)
    }

    /// "When [condition]", a state trigger (CR 603.8).
    pub const fn state(condition: &'static Condition) -> Trigger {
        Trigger::of(TriggerEvent::State(condition), Subject::A(Filter::Any))
    }
}
