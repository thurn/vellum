//! What other permanents enter with because of this one.

use super::super::Ctx;
use super::super::abilities;
use super::super::filters::Kind;
use super::super::words::{number, with_article};
use super::replacement_destination;
use crate::ability::Ability;
use crate::continuous::{Replaced, Rewrite};
use crate::counter::CounterKind;
use crate::effect::{Amount, Comparison};
use crate::filter::{Filter, Stat};
use crate::ids::Zone;

impl Ctx {
    /// "Each other Vehicle and creature you control enters with an additional +1/+1 counter on
    /// it if its mana value is 4 or less. Otherwise, it enters with three additional +1/+1
    /// counters on it": two replacements whose filters differ only in which side of one mana
    /// value they take, so each object gets exactly one of them
    /// ([CR 614.1c](https://yawgatog.com/resources/magic-rules/#R6141c)).
    pub(in crate::render) fn others_enter_by_mana_value(
        &mut self,
        before: &Ability,
        ability: &Ability,
    ) -> Option<String> {
        let split = |ability: &Ability| {
            if ability.condition().is_some() {
                return None;
            }
            let replacement = ability.replacement()?;
            let (Replaced::Enters { objects, .. }, Rewrite::EntersWithCounters(kind, n)) =
                (&replacement.replaces, &replacement.rewrite)
            else {
                return None;
            };
            let Filter::All([rest @ .., last]) = **objects else {
                return None;
            };
            Some((rest, last.stat_number(Stat::ManaValue)?, *kind, **n))
        };
        let (rest, low, kind, first) = split(before)?;
        let (same, high, same_kind, second) = split(ability)?;
        let (Comparison::AtMost, most) = low else {
            return None;
        };
        if rest != same || kind != same_kind || high != (Comparison::AtLeast, most.checked_add(1)?)
        {
            return None;
        }
        // The object is named once, and both its kinds enter: "Vehicle and creature".
        let first = self.others_entering(Filter::All(rest), kind, first, "and");
        let second = self.others_entering(Filter::All(rest), kind, second, "and");
        let (_, second) = second.split_once(" enters with ")?;
        Some(abilities::sentences(&[format!(
            "{first} if its mana value is {most} or less. Otherwise, it enters with {second}"
        )]))
    }

    /// "Each other non-Human creature you control enters with an additional +1/+1 counter on
    /// it" ([`crate::Replacement::others_enter_with_counters`]).
    pub(super) fn others_enter_with_counters(
        &mut self,
        objects: Filter,
        kind: CounterKind,
        n: Amount,
    ) -> String {
        self.others_entering(objects, kind, n, "or")
    }

    /// [`Ctx::others_enter_with_counters`] with the kinds of object joined by `joiner`.
    fn others_entering(
        &mut self,
        objects: Filter,
        kind: CounterKind,
        n: Amount,
        joiner: &str,
    ) -> String {
        let noun = Kind::Permanent;
        let what = self.noun(objects, noun).phrase_joined(noun, false, joiner);
        let name = kind.name();
        if let Amount::PlayersWho(players, condition) = n {
            return self.others_enter_for_players_who(&what, kind, players, *condition);
        }
        if let Amount::Tally(players, crate::Tally::LandsEntered, _) = n {
            let lands = self.lands_entered(players);
            return format!(
                "each {what} enters with an additional {name} counter on it for each {lands}"
            );
        }
        // "For each Angel you already control": the permanent entering is not there yet to be
        // counted ([CR 614.12](https://yawgatog.com/resources/magic-rules/#R61412)).
        if let Amount::Count(counted) = n {
            let each = self.one_of_counted(*counted);
            let each = match each.strip_suffix("you control") {
                Some(kind) => format!("{kind}you already control"),
                None => each,
            };
            return format!(
                "each other {what} enters with an additional {name} counter on it for each {each}"
            );
        }
        let counters = if let Amount::Fixed(k) = n {
            if k == 1 {
                format!("an additional {name} counter")
            } else {
                format!("{} additional {name} counters", number(k))
            }
        } else {
            let one = format!("additional {name} counter");
            self.count_of(n, &one, &format!("{one}s"))
        };
        format!("each other {what} enters with {counters} on it")
    }
}

impl Ctx {
    pub(super) fn replaced_enter(
        &mut self,
        objects: Filter,
        not_cast: bool,
        instead: Zone,
    ) -> String {
        let kind = Kind::Permanent;
        let what = with_article(&self.noun(objects, kind).singular(kind));
        let cast = if not_cast { " and it wasn't cast" } else { "" };
        let instead = replacement_destination(instead);
        format!("if {what} would enter{cast}, {instead}")
    }

    /// "If a nontoken creature an opponent controls would die, instead exile it and you gain 2
    /// life", the body of `ability` being what is done beside the exile.
    pub(super) fn exiled_dying(&mut self, objects: Filter, ability: &Ability) -> String {
        let what = self
            .noun(objects, Kind::Permanent)
            .indefinite(Kind::Permanent);
        let then = self.body(ability.body()).join(" and ");
        format!("if {what} would die, instead exile it and {then}")
    }
}
