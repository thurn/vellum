//! "The same is true for ...": one instruction repeated for one keyword after another, or one ban for
//! one card type after another.

use super::Ctx;
use super::filters::Kind;
use super::words::{keywords, list};
use crate::ability::Ability;
use crate::continuous::{Governed, When};
use crate::effect::{Amount, Comparison, Condition, Effect, Objects, Players};
use crate::filter::Filter;
use crate::{Duration, Keywords, Modification, Types, Zone};

/// "[Objects] gain [keyword] [duration] if a [kind] in your graveyard has [keyword]", or "if
/// you control a [kind] with [keyword]".
#[derive(Clone, Copy, PartialEq)]
struct Gained {
    /// Where the permanent or card that has the keyword is looked for.
    zone: Zone,
    kind: Filter,
    gainers: Objects,
    duration: Duration,
}

/// The parts of such an instruction, and its keyword. The condition and the gain must name
/// the same keyword.
fn gained(effect: &Effect) -> Option<(Gained, Keywords, &Effect)> {
    let Effect::If {
        condition:
            Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: zone @ (Zone::Graveyard | Zone::Battlefield),
                    filter:
                        Filter::All(&[kind, Filter::Whose(&Players::You), Filter::Keywords(had)]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
        then,
        otherwise: None,
    } = *effect
    else {
        return None;
    };
    let Effect::Modify {
        objects,
        modifications: &[Modification::AddKeywords(gained)],
        duration,
    } = *then
    else {
        return None;
    };
    let shared = Gained {
        zone,
        kind,
        gainers: objects,
        duration,
    };
    (had == gained).then_some((shared, gained, then))
}

/// The card type in "Each opponent who controls more creatures than you can't cast creature spells.",
/// where both are the same.
fn outnumbered_ban(ability: &Ability) -> Option<Types> {
    let rule = ability.rule().filter(|_| ability.condition().is_none())?;
    match (rule.players, rule.what, rule.when) {
        (
            Players::OpponentsControllingMore(more),
            Governed::CastSpells(Filter::Types(spells)),
            When::Never,
        ) if more == spells => Some(more),
        _ => None,
    }
}

/// The spells in "[A player] can't play lands or cast artifact, creature, or enchantment spells.",
/// where `ability` keeps from casting the same player whom `before` keeps from playing lands, in the
/// same paragraph.
fn cast_beside_lands(before: &Ability, ability: &Ability) -> Option<Filter> {
    let lands = before.rule().filter(|_| before.condition().is_none())?;
    let spells = ability.rule().filter(|_| ability.condition().is_none())?;
    match (lands.what, lands.when, spells.what, spells.when) {
        (Governed::PlayLands, When::Never, Governed::CastSpells(filter), When::Never)
            if ability.shares_paragraph() && lands.players == spells.players =>
        {
            Some(filter)
        }
        _ => None,
    }
}

/// How the sentence that adds a type begins.
const SAME_IS_TRUE: &str = " The same is true for ";

impl Ctx {
    /// "Each opponent who controls more creatures than you can't cast creature spells. The same is
    /// true for artifacts and enchantments.": adds `ability`, the ban for one more type, to the last
    /// paragraph, which says `before`. Or "[A player] can't play lands or cast artifact, creature, or
    /// enchantment spells." ([`cast_beside_lands`]).
    pub(super) fn same_ban_is_true(
        &mut self,
        before: &Ability,
        ability: &Ability,
        lines: &mut [String],
    ) -> bool {
        if let Some(spells) = cast_beside_lands(before, ability)
            && let Some(last) = lines.last_mut()
        {
            let spells = self.noun(spells, Kind::Spell).plural(Kind::Spell);
            last.pop();
            last.extend([" or cast ", &spells, "."]);
            return true;
        }
        let (Some(_), Some(types), Some(last)) = (
            outnumbered_ban(before),
            outnumbered_ban(ability),
            lines.last_mut(),
        ) else {
            return false;
        };
        let what = self
            .noun(Filter::Types(types), Kind::Permanent)
            .plural(Kind::Permanent);
        let Some((_, said)) = last.split_once(SAME_IS_TRUE) else {
            last.extend([SAME_IS_TRUE, &what, "."]);
            return true;
        };
        // Two more types are all that a card says.
        if said.contains(" and ") {
            return false;
        }
        last.pop();
        last.extend([" and ", &what, "."]);
        true
    }

    /// "Creatures you control gain flying until end of turn if a creature card in your
    /// graveyard has flying. The same is true for first strike, ..., and vigilance." The keyword
    /// may instead be asked of the permanents you control.
    pub(super) fn same_is_true(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [first, rest @ ..] = effects else {
            return None;
        };
        if rest.is_empty() {
            return None;
        }
        let (shared, keyword, gain) = gained(first)?;
        let mut others = Vec::new();
        for effect in rest {
            let (next, keyword, _) = gained(effect)?;
            let [name] = <[String; 1]>::try_from(keywords(keyword)).ok()?;
            if next != shared {
                return None;
            }
            others.push(name);
        }
        let [name] = <[String; 1]>::try_from(keywords(keyword)).ok()?;
        let gain = self.effect(gain).join(" ");
        let what = Kind::of_zone(shared.zone);
        let kind = self.noun(shared.kind, what).indefinite(what);
        let has = if shared.zone == Zone::Battlefield {
            format!("you control {kind} with {name}")
        } else {
            format!("{kind} in your graveyard has {name}")
        };
        Some(vec![
            format!("{gain} if {has}"),
            format!("the same is true for {}", list(&others, "and")),
        ])
    }
}
