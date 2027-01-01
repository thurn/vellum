//! Templates for counters put on objects, removed from them and entered with.

use std::fmt::Write as _;

use super::super::Ctx;
use super::super::filters::names_noncreatures;
use super::super::words::{number, plural, with_article};
use crate::counter::CounterKind;
use crate::effect::{Amount, Objects, Players};
use crate::trigger::{ManaEvent, Subject, TriggerEvent};
use crate::{Filter, Zone};

impl Ctx {
    /// "Put a +1/+1 counter on target creature", or with `on` false, "remove two charge
    /// counters from this artifact".
    pub(in crate::render) fn counters(
        &mut self,
        objects: Objects,
        kind: CounterKind,
        count: Amount,
        on: bool,
    ) -> Vec<String> {
        if let (Amount::OfEach(amount), Objects::All { zone, filter }) = (count, objects) {
            return self.counters_of_each(zone, filter, kind, *amount);
        }
        // Clay Champion's "choose up to two other target creatures you control. For each {W}{W}
        // spent to cast this creature, put a +1/+1 counter on each of them".
        if let Objects::Target(_) = objects
            && let Some((times, group)) = super::super::words::spent_groups(count)
        {
            let what = self.objects(objects);
            let counter = format!("{} counter", kind.name());
            let counters = super::super::words::counted(times, &counter, &format!("{counter}s"));
            return vec![format!(
                "choose {what}. for each {group} spent to cast it, put {counters} on each of them"
            )];
        }
        let name = kind.name();
        let mut each = String::new();
        let counters = if let Some(total) = self.two_zone_total(count) {
            self.x_is = Some(total);
            format!("X {name} counters")
        } else if on
            && let Amount::DividedBy {
                of: &Amount::Count(counted),
                by: by @ 2..,
            } = count
        {
            // "A +1/+1 counter on each of them for every three cards in your graveyard."
            let group = self.counted_objects(*counted);
            each = format!(" for every {} {group}", number(by));
            format!("a {name} counter")
        } else if let Some((n, one)) = self.counters_beyond_the_first(count) {
            // "A +1/+1 counter on it for each other Zombie ...": what is counted comes last.
            each = format!(" for each {one}");
            match n {
                1 => format!("a {name} counter"),
                _ => format!("{} {name} counters", number(n)),
            }
        } else if !on
            && let Amount::Counters(from, counted_kind) = count
            && from == objects
            && counted_kind == kind
        {
            format!("all {name} counters")
        } else if on && self.where_x && self.says_x(count) {
            // "Put X +1/+1 counters on target creature you control, where X is the number of
            // +1/+1 counters on this creature."
            format!("X {name} counters")
        } else if on
            && count == Amount::Counters(Objects::This, kind)
            && self
                .trigger
                .is_some_and(|t| matches!(t.subject, Subject::This))
        {
            // "When this creature leaves the battlefield, put its +1/+1 counters on ...".
            format!("its {name} counters")
        } else {
            self.count_of(
                count,
                &format!("{name} counter"),
                &format!("{name} counters"),
            )
        };
        // "Put a number of +1/+1 counters on it equal to the amount of mana this creature produced",
        // and "... equal to your devotion to green".
        let mut equal = String::new();
        let counters = if matches!(count, Amount::Devotion { .. })
            || count == Amount::Carried
                && (self.ability.and_then(|ability| ability.trigger()))
                    .is_some_and(|t| t.event == TriggerEvent::Mana(ManaEvent::AbilityResolves))
        {
            equal = format!(" equal to {}", self.amount(count));
            format!("a number of {name} counters")
        } else {
            counters
        };
        let (verb, word) = if on {
            (("put", "puts"), "on")
        } else {
            (("remove", "removes"), "from")
        };
        if on && let Some(clauses) = self.counters_on_one_of_each(objects, &counters, verb) {
            return clauses;
        }
        let on_what = format!("{word} {}{each}", self.each_counted_on(objects));
        // "Put a +1/+1 counter on this creature for each creature that left the battlefield under
        // your control this turn."
        let rest = match counters.split_once(" for each ") {
            Some((one, each))
                if matches!(
                    count,
                    Amount::Tally(..) | Amount::DestroyedThisWay | Amount::CountersPutThisWay
                ) || on
                    && matches!(
                        count,
                        Amount::Count(_)
                            | Amount::PlayersWho(..)
                            | Amount::Votes(_)
                            | Amount::Times(_, Amount::Votes(_))
                    ) =>
            {
                format!("{one} {on_what} for each {each}")
            }
            // "Put a number of +1/+1 counters on this creature equal to ...": a short object
            // comes before what the number equals.
            _ => match counters.split_once(" equal to ") {
                Some((some, amount)) if on && objects == Objects::This => {
                    format!("{some} {on_what} equal to {amount}{equal}")
                }
                _ => format!("{counters} {on_what}{equal}"),
            },
        };
        vec![self.clause(Players::You, verb, |_| rest.clone())]
    }

    /// "For each player, put a contested counter on target land that player controls": one
    /// target is required of each. Nothing for any other instruction.
    fn counters_on_one_of_each(
        &mut self,
        objects: Objects,
        counters: &str,
        verb: (&str, &str),
    ) -> Option<Vec<String>> {
        let Objects::Target(spec) = objects else {
            return None;
        };
        let required = self.targets.get(spec.index()).is_some_and(|s| !s.optional);
        let lead = self.per_lead(objects);
        if !required || lead.is_empty() {
            return None;
        }
        let what = self.objects(objects);
        let clause = self.clause(Players::You, verb, |_| format!("{counters} on {what}"));
        Some(vec![format!("{lead}{clause}")])
    }

    /// Who the counters go on. Each permanent gets its own, so those that a player controls
    /// are "each creature target player controls".
    fn each_counted_on(&mut self, objects: Objects) -> String {
        if let Objects::InZoneOf {
            zone: crate::Zone::Battlefield,
            players,
            filter,
        } = objects
        {
            let kind = super::super::filters::Kind::Permanent;
            let one = self.noun(filter, kind).each_one(kind);
            return format!("each {one} {}", self.controls(*players, true));
        }
        self.each_of(objects)
    }

    /// Slime Against Humanity's "two plus the total number of cards you own in exile and in
    /// your graveyard that are Oozes or are named ~": a number plus the counts of one
    /// subtype or name among your cards in those two zones.
    fn two_zone_total(&mut self, amount: Amount) -> Option<String> {
        let Amount::Plus(n, &Amount::Sum(&Amount::Count(exiled), &Amount::Count(buried))) = amount
        else {
            return None;
        };
        let (
            Objects::All {
                zone: Zone::Exile,
                filter: Filter::All(&[Filter::Owned(&Players::You), first]),
            },
            Objects::InZoneOf {
                zone: Zone::Graveyard,
                players: &Players::You,
                filter: second,
            },
        ) = (*exiled, *buried)
        else {
            return None;
        };
        let Filter::AnyOf(&[Filter::SubtypeWord(word), Filter::Named(name)]) = first else {
            return None;
        };
        let subtype = word.read(&self.words);
        (first == second).then(|| {
            format!(
                "{} plus the total number of cards you own in exile and in your graveyard that \
                 are {} or are named {name}",
                number(n),
                plural(subtype.name())
            )
        })
    }

    /// "For each creature you control with power greater than that creature's base power, put a
    /// number of +1/+1 counters on that creature equal to the difference" ([`Amount::OfEach`]).
    fn counters_of_each(
        &mut self,
        zone: crate::Zone,
        filter: crate::Filter,
        kind: CounterKind,
        amount: Amount,
    ) -> Vec<String> {
        let reference = if names_noncreatures(&filter) == Some(false) {
            "that creature"
        } else {
            "that permanent"
        };
        let saved = self.each.replace(crate::render::EachObject {
            yours: false,
            reference,
        });
        let each = self.every_object(zone, filter, false);
        let amount = self.amount(amount);
        self.each = saved;
        vec![format!(
            "for each {each}, put a number of {} counters on {reference} equal to {amount}",
            kind.name()
        )]
    }

    /// "Put up to X +1/+0 counters on this creature." A limit that is the lesser of an amount
    /// and a number less the counters already there adds the sentence that says so.
    pub(in crate::render) fn counters_up_to_amount(
        &mut self,
        objects: Objects,
        kind: CounterKind,
        most: Amount,
    ) -> String {
        // `most - (most - room)` is the lesser of the two, as no amount goes below 0.
        let capped = if let Amount::Difference(&asked, &Amount::Difference(&again, &room)) = most
            && asked == again
            && let Amount::Difference(&Amount::Fixed(cap), &Amount::Counters(on, of)) = room
            && on == objects
            && of == kind
        {
            Some((asked, cap))
        } else {
            None
        };
        let asked = self.amount(capped.map_or(most, |(asked, _)| asked));
        let on = self.each_of(objects);
        let rest = format!("up to {asked} {} counters on {on}", kind.name());
        let mut said = self.clause(Players::You, ("put", "puts"), |_| rest.clone());
        if let Some((_, cap)) = capped {
            let on = self.each_of(objects);
            let _ = write!(
                said,
                ". this ability can't cause the total number of {} counters on {on} to be greater \
                 than {}",
                kind.name(),
                number(cap),
            );
        }
        said
    }

    /// "Target player puts a +1/+1 counter on each creature they control."
    pub(in crate::render) fn counters_by(
        &mut self,
        player: Players,
        objects: Objects,
        kind: CounterKind,
        count: u8,
    ) -> Vec<String> {
        let name = kind.name();
        let counters = if count == 1 {
            with_article(&format!("{name} counter"))
        } else {
            format!("{} {name} counters", number(count))
        };
        vec![self.clause(player, ("put", "puts"), |c| {
            // The permanents the player putting the counters controls are "each creature they
            // control".
            let on = match objects {
                Objects::InZoneOf {
                    zone: Zone::Battlefield,
                    players,
                    filter,
                } if *players == player => {
                    let kind = super::super::filters::Kind::Permanent;
                    let one = c.noun(filter, kind).each_one(kind);
                    format!("each {one} they control")
                }
                _ => c.each_of(objects),
            };
            format!("{counters} on {on}")
        })]
    }

    /// "Put up to three lore counters on it."
    pub(in crate::render) fn counters_up_to(
        &mut self,
        objects: Objects,
        kind: CounterKind,
        most: u8,
    ) -> Vec<String> {
        let unit = if most == 1 { "counter" } else { "counters" };
        let rest = format!(
            "up to {} {} {unit} on {}",
            number(most),
            kind.name(),
            self.each_of(objects)
        );
        vec![self.clause(Players::You, ("put", "puts"), |_| rest.clone())]
    }

    /// "Put a +1/+1 counter on it and a +1/+1 counter on this creature", where the object an
    /// ability triggered on is "it".
    pub(in crate::render) fn counters_to_both(
        &mut self,
        first: Objects,
        second: Objects,
        kind: CounterKind,
        count: u8,
    ) -> Vec<String> {
        let counters = if count == 1 {
            format!("{} counter", with_article(kind.name()))
        } else {
            format!("{} {} counters", number(count), kind.name())
        };
        let on = if first == Objects::TriggeredOn {
            "it".to_owned()
        } else {
            self.objects(first)
        };
        let second = self.objects(second);
        // "Put an everything counter on each of up to one target land and up to one target
        // creature" ([`crate::Wording::says_each`]).
        let rest = if self.says_each() {
            format!("{counters} on each of {on} and {second}")
        } else {
            format!("{counters} on {on} and {counters} on {second}")
        };
        vec![self.clause(Players::You, ("put", "puts"), |_| rest.clone())]
    }

    /// "Put a +1/+1 counter and a trample counter on target creature". Two sets of objects
    /// named at once are each said with the counters: "on that creature and ... on Arwen".
    pub(in crate::render) fn counter_kinds(
        &mut self,
        objects: Objects,
        kinds: &[(CounterKind, u8)],
    ) -> Vec<String> {
        let each: Vec<String> = kinds
            .iter()
            .map(|&(kind, count)| {
                if count == 1 {
                    format!("{} counter", with_article(kind.name()))
                } else {
                    format!("{} {} counters", number(count), kind.name())
                }
            })
            .collect();
        let counters = crate::render::words::list(&each, "and");
        // "Choose target creature. Put ... on that creature."
        let lead = match objects {
            Objects::Target(spec) if self.says_target_first() => {
                self.target(spec).map(|chosen| format!("choose {chosen}"))
            }
            _ => None,
        };
        let rest = if let Objects::And(one, other) = objects {
            let first = self.each_of(*one);
            let second = self.each_of(*other);
            format!("{counters} on {first} and {counters} on {second}")
        } else {
            format!("{counters} on {}", self.each_of(objects))
        };
        let put = self.clause(Players::You, ("put", "puts"), |_| rest.clone());
        lead.into_iter().chain([put]).collect()
    }

    /// "Put your choice of a +1/+1 counter or two charge counters on up to one other target
    /// artifact" ([`crate::CounterChoice::AddCountersOfChoice`]).
    pub(in crate::render) fn add_counters_of_choice(
        &mut self,
        objects: Objects,
        options: &[(CounterKind, u8)],
    ) -> String {
        let each: Vec<String> = options
            .iter()
            .map(|&(kind, count)| {
                if count == 1 {
                    format!("{} counter", with_article(kind.name()))
                } else {
                    format!("{} {} counters", number(count), kind.name())
                }
            })
            .collect();
        let counters = crate::render::words::list(&each, "or");
        let on = self.each_of(objects);
        self.clause(Players::You, ("put", "puts"), |_| {
            format!("your choice of {counters} on {on}")
        })
    }

    /// "That creature enters with an additional +1/+1 counter on it for each Wolf you control."
    pub(in crate::render) fn enters_with_additional(
        &mut self,
        spells: Objects,
        kind: CounterKind,
        count: Amount,
    ) -> Vec<String> {
        // What enters is the permanent the spell becomes, named by the cast trigger's filter.
        let what = if self.names_you_spending() {
            self.objects(spells)
        } else if spells == Objects::TriggeredOn
            && let Some(Subject::A(filter) | Subject::Another(filter)) =
                self.trigger.map(|t| t.subject)
        {
            if filter == Filter::Types(crate::Types::PLANESWALKER)
                || matches!(filter, Filter::All(parts) if parts.contains(&Filter::Types(crate::Types::PLANESWALKER)))
            {
                "that planeswalker".to_owned()
            } else if names_noncreatures(&filter) == Some(false) {
                "that creature".to_owned()
            } else {
                "that permanent".to_owned()
            }
        } else {
            self.objects(spells)
        };
        let one = format!("additional {} counter", kind.name());
        let mut each = String::new();
        let counters = if count == Amount::Fixed(1) {
            format!("an {one}")
        } else if let Amount::Count(objects) = count {
            each = format!(" for each {}", self.one_of_counted(*objects));
            format!("an {one}")
        } else {
            self.count_of(count, &one, &format!("{one}s"))
        };
        vec![format!("{what} enters with {counters} on it{each}")]
    }
}
