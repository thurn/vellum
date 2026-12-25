//! Counters put on a permanent: "whenever one or more +1/+1 counters are put on this
//! creature".

use super::{Subject, Trigger, TriggerEvent};
use crate::counter::CounterKind;
use crate::effect::Players;
use crate::filter::Filter;

impl Trigger {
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
