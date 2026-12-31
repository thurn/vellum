//! The templates of an effect that the counters of what it affects keep going
//! ([`Duration::WhileAffectedHas`](crate::Duration::WhileAffectedHas)), or another quality of it
//! ([`Duration::WhileAffectedMatches`](crate::Duration::WhileAffectedMatches)).

use super::Ctx;
use super::abilities::Part;
use super::filters::Kind;
use super::words::list;
use crate::continuous::{Duration, Modification};
use crate::effect::{Effect, Objects};
use crate::filter::Filter;

/// How long an effect lasts that a quality of what it affects, `who`, keeps going: "for as long as
/// that creature is enchanted".
pub(super) fn while_it_is(filter: &Filter, who: &str) -> String {
    let quality = if matches!(filter, Filter::Equipped) {
        "equipped"
    } else {
        "enchanted"
    };
    format!("for as long as {who} is {quality}")
}

/// How long an effect lasts that ends once `this`, its source, untaps or the creature it affects is
/// the stronger ([`crate::Duration::WhileSourceTappedAnd`]).
pub(super) fn while_tapped_and_weaker(this: &str) -> String {
    let power = super::words::possessive(this);
    format!(
        "for as long as {this} remains tapped and that creature's power remains less than or \
         equal to {power} power"
    )
}

/// How long an effect lasts that waits for a player to cast a spell, "until a player casts a
/// creature spell" ([`crate::Duration::UntilPlayerCasts`]), for a number to be rolled
/// ([`crate::Duration::EndOfTurnOrRolled`]), for a permanent a delayed ability carries to leave
/// ([`crate::Duration::WhileFirstCarriedRemains`]), or for a card to leave the top of a library
/// ([`crate::Duration::WhileTopOfLibrary`]).
///
/// # Panics
///
/// For any other duration, which no caller gives.
pub(super) fn waiting_words(duration: Duration) -> String {
    match duration {
        Duration::UntilPlayerCasts(filter) => {
            let spell = Ctx::bare(crate::AbilityKind::Spell).noun(*filter, Kind::Spell);
            format!("until a player casts {}", spell.indefinite(Kind::Spell))
        }
        Duration::EndOfTurnOrRolled(number) => format!(
            "until end of turn, or until any player rolls a {number}, whichever comes first"
        ),
        Duration::WhileFirstCarriedRemains => {
            "for as long as that permanent is on the battlefield".to_owned()
        }
        Duration::WhileTopOfLibrary => "until end of turn, for as long as that card remains on \
                                        top of your library"
            .to_owned(),
        _ => unreachable!("a duration that waits for a cast or a library's top card"),
    }
}

impl Ctx {
    /// "Until end of turn, for as long as that card remains on top of your library, play with the
    /// top card of your library revealed and you may play that card ...": a rule change and a
    /// permission for [`Objects::Those`] that both last that long say so once.
    pub(super) fn while_top_of_library(
        &mut self,
        effect: &Effect,
        next: &Effect,
    ) -> Option<String> {
        let (
            &Effect::ChangeRule {
                rule,
                duration: Duration::WhileTopOfLibrary,
            },
            &Effect::PermitCast {
                player,
                cards: Objects::Those,
                duration: duration @ Duration::WhileTopOfLibrary,
                terms,
            },
        ) = (effect, next)
        else {
            return None;
        };
        let mut clauses = self.change_rule(rule, duration);
        let permission = self.permit_cast(player, Objects::Those, duration, terms);
        let lead = self.duration_prefix(duration);
        let (first, rest) = permission.split_first()?;
        let first = first.strip_prefix(&lead).unwrap_or(first);
        let changed = clauses.pop()?;
        clauses.push(format!("{changed} and {first}"));
        clauses.extend(rest.iter().cloned());
        Some(clauses.join(". "))
    }

    /// "That creature": what an instruction affects, named again after it named its target, which
    /// "it" would leave unclear.
    pub(super) fn affected_again(&mut self, objects: Objects) -> String {
        if let Objects::Target(spec) = objects
            && let Some(target) = self.targets.get(spec.index())
        {
            // "That creature", of "target creature an opponent controls".
            let kind = match target.filter {
                Filter::All(parts) => (parts.iter().copied())
                    .find(|part| matches!(part, Filter::Types(_)))
                    .unwrap_or(target.filter),
                filter => filter,
            };
            let noun = self.noun(kind, Kind::Permanent);
            format!("that {}", noun.singular(Kind::Permanent))
        } else {
            self.objects(objects)
        }
    }

    /// "For as long as that land has a blight counter on it, it loses all land types and
    /// abilities and has "{T}: Add {C}."": the duration names what is affected, and what it does
    /// is said as a static ability says it ([`crate::Duration::WhileAffectedHas`]).
    pub(super) fn modify_while_it_has(
        &mut self,
        objects: Objects,
        modifications: &[Modification],
        kind: crate::CounterKind,
    ) -> String {
        if modifications == [Modification::Control] {
            let text = self.modify_lasting(
                objects,
                modifications,
                crate::Duration::WhileAffectedHas(kind),
            );
            let lasts = super::words::while_it_has(kind, "it");
            return format!("{text} {lasts}");
        }
        let who = self.affected_again(objects);
        let mut predicates = Vec::new();
        let mut parts = modifications;
        while let Some((&first, rest)) = parts.split_first() {
            parts = rest;
            if let (Modification::LoseLandTypes, [Modification::LoseAllAbilities, after @ ..]) =
                (first, rest)
            {
                predicates.push("loses all land types and abilities".to_owned());
                parts = after;
                continue;
            }
            let (Part::Clause(said) | Part::Predicate(said)) =
                self.layered_part(first, "it", false);
            predicates.push(said);
        }
        format!(
            "{}, it {}",
            super::words::while_it_has(kind, &who),
            list(&predicates, "and")
        )
    }
}
