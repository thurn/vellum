//! What other permanents enter with because of this one.

use super::super::Ctx;
use super::super::abilities;
use super::super::conditions::kind_of;
use super::super::filters::Kind;
use super::super::words::{number, with_article};
use super::replacement_destination;
use crate::ability::Ability;
use crate::characteristics::Subtype;
use crate::continuous::{Duration, Modification, Replaced, Rewrite};
use crate::counter::CounterKind;
use crate::effect::{Amount, Comparison, Objects, PaidAmount, Players};
use crate::filter::{Filter, Stat};
use crate::ids::Zone;

impl Ctx {
    /// Entry changes that last beyond the spell or ability that creates them: "until end of turn, if
    /// a nontoken creature would enter and it wasn't cast, exile it instead".
    pub(in crate::render) fn lasting_enter(
        &mut self,
        objects: Filter,
        not_cast: bool,
        rewrite: Rewrite,
        duration: Duration,
        prefix: &str,
    ) -> String {
        if let Rewrite::EntersWithCounters(kind, n) = rewrite {
            let clause = self.each_enters_with_counters(objects, kind, *n);
            // "This turn, each creature you control enters with ...".
            if duration == Duration::EndOfTurn {
                return format!("this turn, {clause}");
            }
            return format!("{prefix}{clause}");
        }
        if let Rewrite::ToZone(instead) = rewrite {
            let clause = self.replaced_enter(objects, not_cast, instead);
            return format!("{prefix}{clause}");
        }
        // "If a creature would enter the battlefield under an opponent's control this turn, it enters
        // under your control instead" ([`crate::Replacement::enter_under`]).
        if let Rewrite::EntersUnder(player) = rewrite {
            let kind = Kind::Permanent;
            let what = self.noun(objects, kind).indefinite(kind);
            let what = what.strip_suffix(" an opponent controls").unwrap_or(&what);
            let (prefix, this_turn) = if duration == Duration::EndOfTurn {
                ("", " this turn")
            } else {
                (prefix, "")
            };
            return format!(
                "{prefix}if {what} would enter the battlefield under an opponent's \
                 control{this_turn}, it enters under {} control instead",
                self.possessive(player)
            );
        }
        if rewrite != Rewrite::EntersTapped {
            return String::new();
        }
        let kind = Kind::Permanent;
        let permanents = self.noun(objects, kind).every(kind, true);
        if duration == Duration::EndOfTurn {
            format!("{permanents} enter tapped this turn")
        } else {
            format!("{prefix}{permanents} enter tapped")
        }
    }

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
        // "Face-down creatures you control enter with a flying counter on them": nothing else
        // gives a face-down permanent counters as it enters, so none is "additional".
        if let (Filter::All(parts), Amount::Fixed(1)) = (objects, n)
            && parts.contains(&Filter::FaceDown)
        {
            let what = self.noun(objects, Kind::Permanent).plural(Kind::Permanent);
            let counter = with_article(kind.name());
            return format!("{what} enter with {counter} counter on them");
        }
        self.others_entering(objects, kind, n, "or")
    }

    /// "Each other creature you control enters with a number of additional +1/+1 counters on it
    /// equal to this creature's power and as a Mutant in addition to its other types"
    /// ([`Rewrite::EntersWithCountersAs`]).
    pub(super) fn others_enter_as(
        &mut self,
        objects: Filter,
        kind: CounterKind,
        n: Amount,
        subtype: Subtype,
    ) -> String {
        let noun = Kind::Permanent;
        let what = self.noun(objects, noun).phrase_joined(noun, false, "or");
        let amount = self.amount(n);
        let name = kind.name();
        let subtype = with_article(subtype.name());
        format!(
            "each other {what} enters with a number of additional {name} counters on it equal to \
             {amount} and as {subtype} in addition to its other types"
        )
    }

    /// "As a historic permanent you control enters, it becomes a 7/7 Dinosaur creature in addition to
    /// its other types" ([`Rewrite::EnterModified`]).
    pub(super) fn others_enter_modified(
        &mut self,
        objects: Filter,
        changes: &[Modification],
    ) -> String {
        let noun = Kind::Permanent;
        let what = self.noun(objects, noun).indefinite(noun);
        let (mut size, mut subtypes, mut types) = (Vec::new(), Vec::new(), Vec::new());
        for change in changes {
            if let Modification::SetBasePt(Amount::Fixed(power), Amount::Fixed(toughness)) = change
            {
                size.push(format!("{power}/{toughness}"));
            } else if let Modification::AddSubtypeWord(word) = change {
                subtypes.push(word.read(&self.words).name().to_owned());
            } else if let Modification::AddTypes(set) = change {
                types.push(super::super::words::type_line(*set));
            }
        }
        let becomes = with_article(&[size, subtypes, types].concat().join(" "));
        format!("as {what} enters, it becomes {becomes} in addition to its other types")
    }

    /// "For each kind of counter on this creature, each other Dinosaur you control enters with a
    /// counter of that kind on it" ([`Rewrite::WithEachCounterKindOn`]).
    pub(super) fn others_enter_with_each_kind_on(
        &mut self,
        objects: Filter,
        source: Objects,
    ) -> String {
        let noun = Kind::Permanent;
        let what = self.noun(objects, noun).phrase_joined(noun, false, "or");
        format!(
            "for each kind of counter on {}, each other {what} enters with a counter of that kind \
             on it",
            self.objects(source)
        )
    }

    /// "Each creature you control enters with an additional +1/+1 counter on it", as an effect that
    /// a spell or ability started says: no permanent makes it, so there is no "other".
    pub(in crate::render) fn each_enters_with_counters(
        &mut self,
        objects: Filter,
        kind: CounterKind,
        n: Amount,
    ) -> String {
        let clause = self.others_entering(objects, kind, n, "or");
        clause.replacen("each other ", "each ", 1)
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
        // "Other creatures you control enter with an additional +1/+1 counter on them for each mana
        // from a Treasure spent to cast them."
        if let Amount::Paid(PaidAmount::ManaSpentFrom { from, .. }) = n {
            let them = self.noun(objects, noun).plural(noun);
            let source = with_article(from.name());
            return format!(
                "other {them} enter with an additional {name} counter on them for each mana from \
                 {source} spent to cast them"
            );
        }
        // "Each creature you control enters with an additional +1/+1 counter on it for each mana
        // from an artifact source spent to cast it."
        if let Amount::Paid(PaidAmount::ManaSpentFromType { from, .. }) = n {
            let source = self
                .noun(Filter::Types(from), Kind::Source)
                .indefinite(Kind::Source);
            return format!(
                "each {what} enters with an additional {name} counter on it for each mana from \
                 {source} spent to cast it"
            );
        }
        // "For each Angel you already control": the permanent entering is not there yet to be
        // counted ([CR 614.12](https://yawgatog.com/resources/magic-rules/#R61412)).
        if let Amount::Distinct(
            crate::Quality::CreatureType,
            Objects::All {
                zone: Zone::Battlefield,
                filter,
            },
        ) = n
        {
            let them = self.noun(objects, noun).plural(noun);
            let among = self
                .noun(*filter, noun)
                .plural(noun)
                .replace("you control", "you already control");
            return format!(
                "{them} enter with an additional {name} counter on them for each creature type among {among}"
            );
        }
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
        // "Each other creature you control enters with a number of additional +1/+1 counters on it
        // equal to Arwen's toughness."
        if let Amount::Power(_) | Amount::Toughness(_) = n {
            let amount = self.amount(n);
            return format!(
                "each other {what} enters with a number of additional {name} counters on it equal \
                 to {amount}"
            );
        }
        // "Each other creature you control enters with an additional X +1/+1 counters on it,
        // where X is the number of +1/+1 counters on this creature."
        if let Amount::Counters(Objects::This, _) = n {
            let amount = self.amount(n);
            return format!(
                "each other {what} enters with an additional X {name} counters on it, where X is \
                 {amount}"
            );
        }
        let counters = if let Amount::Fixed(k) = n {
            additional(k, kind)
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
        self.carried_sacrificed =
            (self.that_noun(objects).strip_prefix("that ")).map(str::to_owned);
        let then = self.body(ability.body()).join(" and ");
        self.carried_sacrificed = None;
        format!("if {what} would die, instead exile it and {then}")
    }

    /// "If enchanted land would be destroyed, instead sacrifice this Aura and that land gains
    /// indestructible until end of turn", the body of `ability` being what is done instead.
    pub(super) fn instead_of_destroying(&mut self, objects: Objects, ability: &Ability) -> String {
        let what = self.objects(objects);
        if ability
            .replacement()
            .is_some_and(|r| r.rewrite == Rewrite::Regenerate)
        {
            return format!("if {what} would be destroyed, regenerate it");
        }
        let noun = (what.strip_prefix("enchanted ")).or_else(|| what.strip_prefix("equipped "));
        let noun = noun.unwrap_or("permanent").to_owned();
        let saved = self.attached_said.replace(noun);
        let instead = self.body(ability.body()).join(" and ");
        self.attached_said = saved;
        format!("if {what} would be destroyed, instead {instead}")
    }

    /// "If another creature you control would be destroyed, instead [the ability's body]"
    /// ([`crate::Replacement::if_another_destroyed`]).
    pub(super) fn instead_of_destroying_another(
        &mut self,
        objects: Filter,
        ability: &Ability,
    ) -> String {
        let what = self
            .noun(objects, Kind::Permanent)
            .singular(Kind::Permanent);
        let instead = self.body(ability.body()).join(" and ");
        format!("if another {what} would be destroyed, instead {instead}")
    }

    /// "If a creature you control would enter, instead it enters tapped and attacking"
    /// ([`crate::Replacement::enter_tapped_and_attacking`]).
    pub(super) fn enters_attacking(&mut self, objects: Filter) -> String {
        let what = (self.noun(objects, Kind::Permanent)).indefinite(Kind::Permanent);
        format!("if {what} would enter, instead it enters tapped and attacking")
    }

    /// "If you would lose the game, instead [the ability's body]"
    /// ([`crate::Replacement::IF_YOU_WOULD_LOSE`]).
    pub(super) fn instead_of_losing(&mut self, ability: &Ability) -> Vec<String> {
        let mut clauses = self.body(ability.body());
        crate::render::clauses::prefix(&mut clauses, "if you would lose the game, instead ");
        clauses
    }

    /// "Land that entered the battlefield under your control this turn".
    pub(in crate::render) fn lands_entered(&mut self, players: Players) -> String {
        format!(
            "land that entered the battlefield under {} control this turn",
            self.possessive(players)
        )
    }

    /// "The next time one or more enchantment creatures you control enter this turn, each enters
    /// with two additional +1/+1 counters on it" ([`crate::Replacement::next_enter_with_counters`]), or
    /// "they enter as copies of that creature" ([`crate::Replacement::next_enter_as_copies_of`]).
    pub(in crate::render) fn next_enter(&mut self, objects: Filter, rewrite: Rewrite) -> String {
        let noun = Kind::Permanent;
        let what = self.noun(objects, noun).phrase_joined(noun, true, "or");
        if let Rewrite::EnterAsCopyOf(of) = rewrite {
            return self.next_enter_as_copies(&what, of);
        }
        let Rewrite::EntersWithCounters(kind, &Amount::Fixed(n)) = rewrite else {
            return String::new();
        };
        let counters = additional(n, kind);
        format!(
            "the next time one or more {what} enter this turn, each enters with {counters} on it"
        )
    }

    /// "Creatures your opponents control enter tapped", or "nontoken creatures you control enter as a
    /// copy of enchanted creature" ([`crate::Replacement::enter_as_copies_of_host`]) or "of this
    /// creature" ([`crate::Replacement::enter_as_copies_of_this`]).
    pub(super) fn all_enter(&mut self, objects: Filter, rewrite: Rewrite) -> String {
        let kind = Kind::Permanent;
        let what = self.noun(objects, kind).every(kind, true);
        if let Rewrite::EnterAsCopyOf(of) = rewrite {
            format!("{what} enter as a copy of {}", self.objects(of))
        } else {
            format!("{what} enter tapped")
        }
    }

    /// "Choose target nonlegendary creature. The next time one or more creatures or planeswalkers
    /// enter this turn, they enter as copies of the chosen creature.", with `what` the permanents
    /// that enter.
    fn next_enter_as_copies(&mut self, what: &str, of: Objects) -> String {
        let then =
            format!("the next time one or more {what} enter this turn, they enter as copies");
        if let Objects::Target(n) = of
            && let Some(target) = self.target(n)
        {
            let kind = Kind::Permanent;
            let filter = (self.targets.get(n.index())).map_or(Filter::Any, |spec| spec.filter);
            let chosen = self.noun(kind_of(filter), kind).singular(kind);
            let then = crate::render::words::capitalized(&then);
            return format!("choose {target}. {then} of the chosen {chosen}");
        }
        format!("{then} of {}", self.objects(of))
    }
}

/// "An additional +1/+1 counter", "two additional +1/+1 counters".
pub(in crate::render) fn additional(n: u8, kind: CounterKind) -> String {
    let name = kind.name();
    if n == 1 {
        format!("an additional {name} counter")
    } else {
        format!("{} additional {name} counters", number(n))
    }
}
