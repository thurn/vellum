//! The wording of counters-put triggers: "whenever one or more +1/+1 counters are put on this
//! creature", "whenever a counter is put on another creature you control", "whenever you put one
//! or more +1/+1 counters on a creature". And of those on counters removed.

use super::Ctx;
use super::filters::Kind;
use super::words::{ordinal, with_article};
use crate::counter::CounterKind;
use crate::effect::Players;
use crate::ids::ZoneSet;
use crate::trigger::{Subject, Trigger, TriggerEvent};

impl Ctx {
    /// "When the last time counter is removed from it" ([`TriggerEvent::LastCounterRemoved`]) and
    /// "whenever one or more loyalty counters are removed from Chandra"
    /// ([`TriggerEvent::CountersRemoved`]).
    pub(super) fn counters_removed_text(&mut self, trigger: &Trigger, kind: CounterKind) -> String {
        let last = matches!(trigger.event, TriggerEvent::LastCounterRemoved(_));
        let object = match trigger.subject {
            Subject::AttachedTo => self.attached_to(),
            Subject::A(filter) if !last => self
                .noun(filter, Kind::Permanent)
                .indefinite(Kind::Permanent),
            Subject::Another(filter) if !last => format!(
                "another {}",
                self.noun(filter, Kind::Permanent).singular(Kind::Permanent)
            ),
            Subject::This
            | Subject::A(_)
            | Subject::Another(_)
            | Subject::Carried(_)
            | Subject::AttackingYouOrYourPlaneswalkers
            | Subject::ThisOr(_) => self.this.clone(),
        };
        // An ability that works only in exile says so, and calls its card "this card": "whenever a
        // time counter is removed from this card while it's exiled".
        let object = if matches!(trigger.subject, Subject::This)
            && (self.ability).is_some_and(|ability| ability.zones() == ZoneSet::EXILE)
        {
            "this card while it's exiled".to_owned()
        } else {
            object
        };
        let kind = kind.name();
        // "Whenever you remove a time counter from this card": the trigger asks who removed it.
        let by_you = trigger.whose == Players::You;
        let (when, counters) = if last {
            ("when", format!("the last {kind} counter"))
        } else if trigger.batched {
            ("whenever", format!("one or more {kind} counters"))
        } else {
            ("whenever", with_article(&format!("{kind} counter")))
        };
        if by_you {
            format!("{when} you remove {counters} from {object}")
        } else {
            let is = if trigger.batched && !last {
                "are"
            } else {
                "is"
            };
            format!("{when} {counters} {is} removed from {object}")
        }
    }

    /// "When the twelfth hour counter is put on this artifact"
    /// ([`TriggerEvent::CounterThreshold`]).
    pub(super) fn counter_threshold_text(
        &mut self,
        trigger: &Trigger,
        kind: CounterKind,
        threshold: u8,
    ) -> String {
        let one = Trigger {
            batched: false,
            ..*trigger
        };
        let counter = with_article(&format!("{} counter", kind.name()));
        let nth = format!("the {} {} counter", ordinal(threshold), kind.name());
        self.counters_put_text(&one, Some(kind))
            .replacen("whenever", "when", 1)
            .replacen(&counter, &nth, 1)
    }

    /// [`crate::TriggerEvent::CountersPut`]: the batched form says "one or more", the other
    /// one counter.
    pub(super) fn counters_put_text(
        &mut self,
        trigger: &Trigger,
        kind: Option<CounterKind>,
    ) -> String {
        let counter = kind.map_or("counter".to_owned(), |kind| {
            format!("{} counter", kind.name())
        });
        let counters = if trigger.batched {
            format!("one or more {counter}s are")
        } else {
            format!("{} is", with_article(&counter))
        };
        let on_any = matches!(trigger.event, TriggerEvent::CountersPutOnAny(_));
        let on = match trigger.subject {
            // "On one or more other Heroes you control": all of them together.
            Subject::A(filter) if on_any => format!(
                "one or more {}",
                self.noun(filter, Kind::Permanent).plural(Kind::Permanent)
            ),
            Subject::Another(filter) if on_any => format!(
                "one or more other {}",
                self.noun(filter, Kind::Permanent).plural(Kind::Permanent)
            ),
            Subject::This | Subject::ThisOr(_) => self.this.clone(),
            Subject::AttachedTo => self.attached_to(),
            Subject::A(filter) => self
                .noun(filter, Kind::Permanent)
                .indefinite(Kind::Permanent),
            Subject::Another(filter) => format!(
                "another {}",
                self.noun(filter, Kind::Permanent).singular(Kind::Permanent)
            ),
            Subject::Carried(filter) => format!(
                "that {}",
                self.noun(filter, Kind::Permanent).singular(Kind::Permanent)
            ),
            Subject::AttackingYouOrYourPlaneswalkers => "a creature".to_owned(),
        };
        if trigger.whose != Players::EachPlayer {
            // "Whenever you put one or more +1/+1 counters on a creature": who puts them.
            let (who, third) = self.trigger_player(trigger.whose);
            let puts = if third { "puts" } else { "put" };
            let what = if trigger.batched {
                format!("one or more {counter}s")
            } else {
                with_article(&counter)
            };
            let on = if trigger.is_on_putters_own() {
                on.replace("that player controls", "they control")
            } else {
                on
            };
            return format!("whenever {who} {puts} {what} on {on}");
        }
        format!("whenever {counters} put on {on}")
    }
}
