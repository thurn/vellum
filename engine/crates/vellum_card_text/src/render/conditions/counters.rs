//! Conditions that compare a counter total with a number ([`crate::Amount::Counters`]).

use super::super::amounts::fixed_product;
use super::super::words::{how_many, number};
use super::Ctx;
use crate::effect::{Amount, Comparison, Condition, Objects};
use crate::{CostAction, CostPart, CounterKind, Subject, TriggerEvent, Types};

/// "You removed two or more loyalty counters to activate it", or with `did` false "you didn't
/// remove two or more loyalty counters to activate it" ([`Condition::RemovedLoyaltyAtLeast`]).
pub(super) fn removed_loyalty(n: u8, did: bool) -> String {
    let removed = if did { "removed" } else { "didn't remove" };
    let many = how_many(Comparison::AtLeast, n);
    format!("you {removed} {many} loyalty counters to activate it")
}

/// "Twenty-five": a number of counters from 21 to 99 in words. [`number`] writes those in digits,
/// as the text of cards does for life totals.
fn tens_and_units(n: u8) -> String {
    const TENS: [&str; 8] = [
        "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
    ];
    let tens = TENS[usize::from(n / 10) - 2];
    match n % 10 {
        0 => tens.to_owned(),
        units => format!("{tens}-{}", number(units)),
    }
}

/// "Three or more", and "thirty or more" where [`how_many`] writes digits.
pub(super) fn how_many_counters(comparison: Comparison, n: u8) -> String {
    match (comparison, n) {
        (Comparison::AtLeast, 21..=99) => format!("{} or more", tens_and_units(n)),
        _ => how_many(comparison, n),
    }
}

impl Ctx {
    /// "There are 1,000 or more time counters on this artifact": a number too large for
    /// [`Ctx::counter_condition`], written in digits.
    pub(super) fn many_counters(
        &mut self,
        left: Amount,
        comparison: Comparison,
        right: Amount,
    ) -> Option<String> {
        let (Amount::Counters(objects, kind), Comparison::AtLeast) = (left, comparison) else {
            return None;
        };
        let number = fixed_product(right)?;
        let on = self.objects(objects);
        Some(format!(
            "there are {number} or more {} counters on {on}",
            kind.name()
        ))
    }

    /// "It has three or more counters on it": the counters of every kind together
    /// ([`crate::Amount::AllCounters`]) compared with `n`.
    pub(super) fn any_counter_condition(
        &mut self,
        objects: Objects,
        comparison: Comparison,
        n: u8,
    ) -> String {
        // "There are two or more counters among creatures you control".
        if matches!(objects, Objects::All { .. }) {
            let among = self.counted_objects(objects);
            return format!(
                "there are {} counters among {among}",
                how_many_counters(comparison, n)
            );
        }
        let subject = self.objects(objects);
        if n == 0 && matches!(comparison, Comparison::Equal | Comparison::AtMost) {
            return format!("{subject} has no counters on it");
        }
        if n == 1 && comparison == Comparison::AtLeast {
            // "Whenever another permanent you control is put into a graveyard from the
            // battlefield, if it had one or more counters on it": what the object that left had.
            if objects == Objects::TriggeredOn
                && (self.trigger).is_some_and(|trigger| {
                    trigger.event == TriggerEvent::Dies
                        || trigger.event == TriggerEvent::Leaves
                        || trigger.event.to_graveyard_from_battlefield()
                })
            {
                let it = self.naming(objects, "it".to_owned());
                return format!("{it} had one or more counters on it");
            }
            return format!("{subject} has a counter on it");
        }
        format!("{subject} has {} counters on it", how_many(comparison, n))
    }

    /// "A counter was put on this creature this turn" ([`Condition::ReceivedCounterThisTurn`]).
    pub(super) fn received_counter(&mut self, objects: Objects, positive: bool) -> String {
        let counter = if positive { "a counter" } else { "no counter" };
        format!("{counter} was put on {} this turn", self.objects(objects))
    }

    /// Whether `amount` is the number of counters that the ability's own condition just asked
    /// about, as "if it had one or more counters on it" does, so that the text calls it "that
    /// number".
    pub(in crate::render) fn is_counter_total_asked(&self, amount: Amount) -> bool {
        matches!(amount, Amount::AllCounters(Objects::TriggeredOn))
            && (self.ability).is_some_and(|ability| {
                matches!(
                    ability.condition(),
                    Some(Condition::Compare(asked, Comparison::AtLeast, Amount::Fixed(1)))
                        if *asked == amount
                )
            })
    }

    /// "It's the first time +1/+1 counters have been put on that permanent this turn"
    /// ([`Condition::FirstCountersOfKindThisTurn`]), or counters of any kind, or "that creature
    /// has become tapped" ([`Condition::FirstTimeTappedThisTurn`]). `it_is` is "it's" or "it isn't".
    pub(super) fn first_time(&mut self, condition: Condition, it_is: &str) -> String {
        let done = match condition {
            Condition::FirstTimeTappedThisTurn(objects) => {
                format!("{} has become tapped", self.changed_permanent(objects))
            }
            Condition::FirstCountersOfKindThisTurn(objects, kind) => format!(
                "{} counters have been put on {}",
                kind.name(),
                self.changed_permanent(objects)
            ),
            _ => "counters have been put on that creature".to_owned(),
        };
        format!("{it_is} the first time {done} this turn")
    }

    /// "That creature", or "that permanent", for the object of the trigger.
    fn changed_permanent(&mut self, objects: Objects) -> String {
        let subject = self.trigger.map(|trigger| trigger.subject);
        match (objects, subject) {
            (Objects::TriggeredOn, Some(Subject::A(filter) | Subject::Another(filter))) => {
                if super::super::enchanted_type(filter) == Some(Types::CREATURE) {
                    "that creature".to_owned()
                } else {
                    "that permanent".to_owned()
                }
            }
            _ => self.objects(objects),
        }
    }

    /// "There are four or more chorus counters on this creature": a counter total compared with
    /// `n`. A set of objects is said "among" them.
    pub(super) fn counter_condition(
        &mut self,
        objects: Objects,
        kind: CounterKind,
        comparison: Comparison,
        n: u8,
    ) -> String {
        let many = how_many_counters(comparison, n);
        // A set of objects is a total across all of them, so "on all creatures you
        // control" would read as a counter on each one. Say "among" instead.
        let on = if matches!(objects, Objects::All { .. } | Objects::InZoneOf { .. }) {
            format!("among {}", self.counted_objects(objects))
        } else {
            format!("on {}", self.objects(objects))
        };
        let set = matches!(objects, Objects::All { .. } | Objects::InZoneOf { .. });
        // A cost that exiles or sacrifices this object moves it before the ability resolves,
        // so its counters are read as they were, and the text says "if it had seven or more
        // verse counters on it". CR 608.2h: "the effect uses the object's last known
        // information".
        // An activation restriction is checked before the cost is paid, so it stays in the
        // present: "Activate only if this artifact has five or more unlock counters on it".
        let left_as_a_cost = objects == Objects::This
            && self.ability.is_some_and(|ability| {
                let restricts = matches!(
                    ability.condition(),
                    Some(Condition::Compare(Amount::Counters(Objects::This, restricted), ..))
                        if *restricted == kind
                );
                !restricts
                    && ability.cost().parts().iter().any(|part| {
                        matches!(
                            part,
                            CostPart::This(CostAction::Exile | CostAction::Sacrifice)
                        )
                    })
            });
        let died = objects == Objects::This
            && self.trigger.is_some_and(|trigger| {
                trigger.event == TriggerEvent::Dies && matches!(trigger.subject, Subject::This)
            });
        if (died || left_as_a_cost) && !(n == 0 || n == 1 && comparison == Comparison::AtLeast) {
            format!("it had {many} {} counters on it", kind.name())
        } else if n == 1 && comparison == Comparison::AtLeast && !set {
            // "If Gemstone Caverns has a luck counter on it", and of a creature that died, "if it
            // had a revival counter on it".
            let has = if died || left_as_a_cost { "had" } else { "has" };
            format!(
                "{} {has} a {} counter on it",
                self.objects(objects),
                kind.name()
            )
        } else if n == 0 && matches!(comparison, Comparison::Equal | Comparison::AtMost) {
            format!("there are no {} counters {on}", kind.name())
        } else {
            // "There is exactly one tide counter on this enchantment."
            let exactly_one = n == 1 && comparison == Comparison::Equal;
            let counters = if n == 1 && comparison == Comparison::AtLeast {
                format!("a {} counter", kind.name())
            } else if exactly_one {
                format!("{many} {} counter", kind.name())
            } else {
                format!("{many} {} counters", kind.name())
            };
            let be = if exactly_one || n == 1 && comparison == Comparison::AtLeast {
                "is"
            } else {
                "are"
            };
            format!("there {be} {counters} {on}")
        }
    }
}

impl Ctx {
    /// "You put a lore counter on this Saga this turn" ([`crate::Condition::PutCounterThisTurn`]),
    /// or with `put` false, that you didn't.
    pub(super) fn put_counter(
        &mut self,
        players: crate::Players,
        objects: crate::Objects,
        kind: crate::CounterKind,
        put: bool,
    ) -> String {
        let counter = crate::render::words::with_article(&format!("{} counter", kind.name()));
        let (who, what) = (self.player(players), self.objects(objects));
        let verb = if put { "put" } else { "didn't put" };
        format!("{who} {verb} {counter} on {what} this turn")
    }
}
