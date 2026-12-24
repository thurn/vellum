//! Conditions about an object that an instruction before moved: the last known power of one
//! that left the battlefield, what a returned permanent is, and what was returned to a hand.

use super::super::filters::Kind;
use super::super::words::with_article;
use super::{Ctx, kind_of};
use crate::target::TargetKind;
use crate::{Amount, Comparison, Condition, Effect, Filter, Objects, Zone};

impl Ctx {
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
        let than = match comparison {
            Comparison::AtLeast => "greater",
            Comparison::AtMost => "less",
            Comparison::Equal | Comparison::MoreThan | Comparison::LessThan | Comparison::Prime => {
                return None;
            }
        };
        let spec = self.targets.get(target.index()).copied()?;
        if moved != objects || spec.kind != TargetKind::Permanent || spec.several() {
            return None;
        }
        let what = self
            .noun(kind_of(spec.filter), Kind::Permanent)
            .singular(Kind::Permanent);
        Some(format!("that {what} had power {n} or {than}"))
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
