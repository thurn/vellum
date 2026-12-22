//! Counters put on a permanent: "whenever one or more +1/+1 counters are put on this
//! creature".

use super::{Subject, Trigger, TriggerEvent};
use crate::counter::CounterKind;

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
}
