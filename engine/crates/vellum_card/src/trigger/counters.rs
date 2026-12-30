//! Counters put on a permanent, "whenever one or more +1/+1 counters are put on this creature",
//! or removed from one.

use super::{Subject, Trigger, TriggerEvent};
use crate::counter::CounterKind;
use crate::effect::Players;
use crate::filter::Filter;

impl Trigger {
    /// "When this enters, for each [kind] counter on it, ... up to one target ..."
    /// ([`TriggerEvent::EntersCounting`]), with [`crate::TargetSpec::up_to_carried`] as its
    /// target: the ability carries how many counters of the kind are on the permanent as it is put
    /// on the stack, whatever X its spell had. Counters that a replacement effect added count, and
    /// a permanent with none lets no target be chosen. Changing the counters later changes nothing
    /// ([CR 601.2c]): "Once the number of targets the spell has is determined, that number doesn't
    /// change, even if the information used to determine the number of targets does." Quarantine
    /// Field.
    ///
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    pub const fn enters_counting(kind: CounterKind) -> Trigger {
        Trigger::of(TriggerEvent::EntersCounting(kind), Subject::This)
    }

    /// "Whenever one or more [kind] counters are removed from [subject]"
    /// ([`TriggerEvent::CountersRemoved`]), as a cost, by an effect, or for loyalty counters by
    /// damage ([CR 306.8]): "Damage dealt to a planeswalker results in that many loyalty counters
    /// being removed from it." It triggers once for all the counters removed at one time, however
    /// many sources dealt the damage ([CR 603.2c]): "An ability triggers only once each time its
    /// trigger event occurs." A permanent that leaves the battlefield has none removed. The
    /// trigger's object is the permanent, and "that much" is the number of counters removed
    /// ([`crate::Amount::Carried`]). Chandra, Fire Artisan.
    ///
    /// [CR 306.8]: https://yawgatog.com/resources/magic-rules/#R3068
    /// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
    pub const fn counters_removed(kind: CounterKind, subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::CountersRemoved(kind), subject).batched()
    }

    /// "Whenever a [kind] counter is removed from [subject]" ([`TriggerEvent::CountersRemoved`]),
    /// once for each counter removed ([CR 603.2c]): "An ability triggers only once each time its
    /// trigger event occurs. However, it can trigger repeatedly if one event contains multiple
    /// occurrences." A permanent that leaves the battlefield has none removed. Protean Hydra.
    ///
    /// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
    pub const fn each_counter_removed(kind: CounterKind, subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::CountersRemoved(kind), subject)
    }

    /// Whether this is about counters that a player puts on "a creature they control": the subject's
    /// filter names the player who puts them, as [`crate::Filter::Whose`] of
    /// [`crate::Players::ThatPlayer`]. That player is then the one the event names for the effect.
    /// Bold Plagiarist.
    pub const fn is_on_putters_own(&self) -> bool {
        if let TriggerEvent::CountersPut(_) = self.event
            && let Subject::A(filter) | Subject::Another(filter) = &self.subject
        {
            filter.reads_carried_player()
        } else {
            false
        }
    }

    /// "Whenever a [kind] counter is put on [subject]", once for each counter, or with `None`
    /// "whenever a counter is put on" ([`TriggerEvent::CountersPut`]). Its
    /// [`Trigger::batched`] form is "whenever one or more [kind] counters are put on
    /// [subject]". The trigger's object is the permanent, which an effect names as
    /// [`crate::Objects::TriggeredOn`], and its amount the number of counters put
    /// ([`crate::Amount::Carried`]). [`Trigger::whose`] says who puts them, "whenever you put
    /// one or more +1/+1 counters on a creature" (Earth Kingdom General), read by [CR 122.6a]:
    /// "If the effect doesn’t specify a player, the object’s controller puts those counters on
    /// it."
    ///
    /// [CR 122.6a]: https://yawgatog.com/resources/magic-rules/#R1226a
    ///
    /// Sharktocrab uses `Some(CounterKind::PlusOne)` and `Subject::This` with
    /// [`Trigger::batched`] so that putting one or more +1/+1 counters on it triggers once.
    pub const fn counters_put(kind: Option<CounterKind>, subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::CountersPut(kind), subject)
    }

    /// "Whenever one or more [kind] counters are put on one or more [permanents]", or with `None`
    /// counters of any kind ([`TriggerEvent::CountersPutOnAny`]): once for each time counters are
    /// put, however many of the permanents get them ([CR 603.2c]): "An ability triggers only once
    /// each time its trigger event occurs." The batched form of [`Trigger::counters_put`] says "on
    /// a creature" and triggers once for each of them. The trigger has no object, because it is
    /// about all of the permanents together. [`Trigger::whose`] says who puts the counters.
    /// Invisible Woman, Sue Storm.
    ///
    /// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
    pub const fn counters_put_on_any(kind: Option<CounterKind>, permanents: Subject) -> Trigger {
        Trigger::of(TriggerEvent::CountersPutOnAny(kind), permanents).batched()
    }

    /// "When the [threshold]th [kind] counter is put on [subject]"
    /// ([`TriggerEvent::CounterThreshold`]). It triggers once when counters of the kind are put
    /// on the permanent that had fewer than `threshold` of them and then has that many or more,
    /// also when it enters with them ([CR 122.6]), and not again while it has that many. It
    /// triggers again if counters are removed and the number is reached anew. It is
    /// [`Trigger::batched`], since all the counters put at one time are one event, and carries no
    /// amount. The trigger's object is the permanent. Midnight Clock.
    ///
    /// [CR 122.6]: https://yawgatog.com/resources/magic-rules/#R1226
    pub const fn counter_threshold(kind: CounterKind, threshold: u8, subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::CounterThreshold { kind, threshold }, subject).batched()
    }

    /// "Whenever [whose] put one or more counters on a permanent or player"
    /// ([`TriggerEvent::CountersPutAnywhere`]), counters of any kind: All Will Be One's. "That
    /// much" is [`crate::Amount::Carried`], the counters put on that permanent or player at one
    /// time ([CR 603.2c]): "An ability triggers only once each time its trigger event occurs.
    /// However, it can trigger repeatedly if one event contains multiple occurrences."
    ///
    /// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
    pub const fn counters_put_anywhere(whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::CountersPutAnywhere, Subject::A(Filter::Any))
            .batched()
            .whose(whose)
    }
}
