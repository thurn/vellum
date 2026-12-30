//! Conditions about an object that an instruction before moved: the last known power of one
//! that left the battlefield, what a returned permanent is, and what was returned to a hand.

use super::super::filters::Kind;
use super::super::words::with_article;
use super::{Ctx, kind_of};
use crate::Players;
use crate::target::TargetKind;
use crate::{Amount, Comparison, Condition, Effect, Filter, Objects, Zone};

impl Ctx {
    /// "You control a prime number of lands": the right amount says nothing.
    pub(super) fn prime(&mut self, left: Amount) -> String {
        match self.holding(left) {
            Some((verb, noun)) => format!("you {verb} a prime number of {noun}"),
            None => format!("{} is a prime number", self.amount(left)),
        }
    }

    /// A comparison that cards word in their own way: of a turn tally, of what an
    /// instruction did "this way", or of a creature that died.
    pub(super) fn compared_in_their_words(
        &mut self,
        left: Amount,
        comparison: Comparison,
        right: Amount,
    ) -> Option<String> {
        if let (
            Amount::Life(Players::You),
            Comparison::AtLeast,
            Amount::Most(Players::EachPlayer, &Amount::Life(Players::You)),
        ) = (left, comparison, right)
        {
            return Some("you have the most life or are tied for most life".to_owned());
        }
        if let Some(said) = self.defender_controls_more(left, comparison, right) {
            return Some(said);
        }
        if let Some(said) = self.defender_controls_the_most(left, comparison, right) {
            return Some(said);
        }
        let tally = self.tally_condition(left, comparison, right);
        tally
            .or_else(|| self.put_on_this_way(left, comparison, right))
            .or_else(|| self.what_the_dead_had(left, comparison, right))
            .or_else(|| self.opponent_has_more(left, comparison, right))
    }

    /// "If its toughness was less than 1": what a creature that died was like as it last
    /// existed on the battlefield is said in the past tense
    /// ([CR 603.10a](https://yawgatog.com/resources/magic-rules/#R60310a)).
    pub(super) fn what_the_dead_had(
        &mut self,
        left: Amount,
        comparison: Comparison,
        right: Amount,
    ) -> Option<String> {
        let (stat, n) = match (left, right) {
            (Amount::Power(Objects::TriggeredOn), Amount::Fixed(n)) => ("power", n),
            (Amount::Toughness(Objects::TriggeredOn), Amount::Fixed(n)) => ("toughness", n),
            _ => return None,
        };
        let event = self.trigger?.event;
        let exploited = matches!(
            event,
            crate::TriggerEvent::Exploits | crate::TriggerEvent::ExploitsMatching(_)
        );
        if !exploited && event != crate::TriggerEvent::Dies {
            return None;
        }
        let compared = match comparison {
            Comparison::AtLeast => format!("{n} or greater"),
            Comparison::AtMost => format!("{n} or less"),
            Comparison::LessThan => format!("less than {n}"),
            Comparison::MoreThan => format!("greater than {n}"),
            Comparison::Equal => n.to_string(),
            Comparison::Prime => return None,
        };
        // "If the exploited creature had power 3 or greater".
        Some(if exploited {
            format!("the exploited creature had {stat} {compared}")
        } else {
            format!("its {stat} was {compared}")
        })
    }

    /// "If its power was different from its base power", of a creature that died
    /// ([`Ctx::what_the_dead_had`]).
    pub(super) fn dead_power_differed(&self, left: Amount, right: Amount) -> Option<String> {
        let dies = (self.trigger).is_some_and(|trigger| trigger.event == crate::TriggerEvent::Dies);
        let compared = (left, right)
            == (
                Amount::Power(Objects::TriggeredOn),
                Amount::BasePower(Objects::TriggeredOn),
            );
        (dies && compared).then(|| "its power was different from its base power".to_owned())
    }

    /// "If that creature had power 2 or less": the instruction before moved the target, so
    /// its power is the one it last had ([CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h):
    /// "the effect uses the object's last known information").
    pub(super) fn had_stat(
        &mut self,
        condition: Condition,
        previous: Option<&Effect>,
    ) -> Option<String> {
        let Condition::Compare(Amount::Power(objects), comparison, Amount::Fixed(n)) = condition
        else {
            return None;
        };
        let than = match comparison {
            Comparison::AtLeast => "greater",
            Comparison::AtMost => "less",
            Comparison::Equal | Comparison::MoreThan | Comparison::LessThan | Comparison::Prime => {
                return None;
            }
        };
        let what = self.moved_target(objects, previous)?;
        Some(format!("that {what} had power {n} or {than}"))
    }

    /// "If that creature had a +1/+1 counter on it" of a permanent target that the instruction
    /// before destroyed or otherwise moved: its counters are the ones it last had
    /// ([CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)).
    pub(super) fn had_counter(
        &mut self,
        condition: Condition,
        previous: Option<&Effect>,
    ) -> Option<String> {
        let Condition::Compare(
            Amount::Counters(objects, kind),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ) = condition
        else {
            return None;
        };
        let what = self.moved_target(objects, previous)?;
        let counter = super::super::arrival::render_counters(kind, 1);
        Some(format!("that {what} had {counter} on it"))
    }

    /// The noun for `objects`, if they are the one permanent target that the instruction before
    /// moved off the battlefield.
    fn moved_target(&mut self, objects: Objects, previous: Option<&Effect>) -> Option<String> {
        let (Effect::Exile(moved)
        | Effect::ExileUntilThisLeaves(moved)
        | Effect::Destroy { objects: moved, .. }
        | Effect::Sacrifice(moved)
        | Effect::ReturnToHand(moved)) = *previous?
        else {
            return None;
        };
        let Objects::Target(target) = objects else {
            return None;
        };
        let spec = self.targets.get(target.index()).copied()?;
        if moved != objects || spec.kind != TargetKind::Permanent || spec.several() {
            return None;
        }
        Some(
            self.noun(kind_of(spec.filter), Kind::Permanent)
                .singular(Kind::Permanent),
        )
    }

    /// "If that creature is a Bird" of an exiled permanent that the instruction before
    /// returned: it is a permanent again, not a "card".
    pub(super) fn returned_is(
        &mut self,
        condition: Condition,
        previous: Option<&Effect>,
    ) -> Option<String> {
        let Condition::Is(Objects::Those, filter) = condition else {
            return None;
        };
        if !matches!(
            previous,
            Some(
                Effect::ReturnToBattlefield(_)
                    | Effect::PutOntoBattlefield(_)
                    | Effect::PutOntoAttached { .. }
                    | Effect::PutOntoAttachedToPlayer { .. }
            )
        ) || !matches!(
            filter,
            Filter::AnyOf(_) | Filter::SubtypeWord(_) | Filter::Types(_)
        ) {
            return None;
        }
        let spec = self.targets.first().copied()?;
        if spec.kind != TargetKind::Permanent || spec.several() {
            return None;
        }
        let what = self
            .noun(kind_of(spec.filter), Kind::Permanent)
            .singular(Kind::Permanent);
        let kind = self.noun(filter, Kind::Permanent).singular(Kind::Permanent);
        Some(format!("that {what} is {}", with_article(&kind)))
    }

    /// "If the token is an Aura", of the one copy the instruction before created.
    pub(super) fn token_is(
        &mut self,
        condition: Condition,
        previous: Option<&Effect>,
    ) -> Option<String> {
        let (
            Condition::Is(Objects::Those, filter @ (Filter::SubtypeWord(_) | Filter::Types(_))),
            Some(Effect::CreateCopies {
                count: Amount::Fixed(1),
                ..
            }),
        ) = (condition, previous)
        else {
            return None;
        };
        let kind = self.noun(filter, Kind::Permanent).singular(Kind::Permanent);
        Some(format!("the token is {}", with_article(&kind)))
    }

    /// "If you control a Squirrel or returned a Squirrel card to your hand this way", after a
    /// card was picked from among some and put into a hand.
    pub(super) fn controls_or_returned(&mut self, condition: Condition) -> Option<String> {
        let Condition::Any(
            &[
                first,
                Condition::Is(Objects::Matching(&Objects::Those, filter), Filter::Any),
            ],
        ) = condition
        else {
            return None;
        };
        if !std::mem::take(&mut self.taken_this_way) {
            return None;
        }
        let first = self.condition(first);
        let card = self
            .noun(filter, Kind::Card(None))
            .indefinite(Kind::Card(None));
        Some(format!("{first} or returned {card} to your hand this way"))
    }
}

/// Whether `parts` are the object being cast from each zone a card can be cast from other than
/// a hand, which Oracle text says as "from anywhere other than your hand".
pub(super) fn cast_from_outside_the_hand(parts: &[Condition]) -> bool {
    let zones = [Zone::Graveyard, Zone::Exile, Zone::Library, Zone::Command];
    parts.len() == zones.len()
        && zones
            .iter()
            .all(|&zone| parts.contains(&Condition::CastFrom(Objects::This, zone)))
}
