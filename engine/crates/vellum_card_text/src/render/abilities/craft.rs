//! Craft's keyword line, as Tithing Blade's "Craft with creature {4}{B}", with the reminder
//! text Oracle prints after it.

use super::{Ability, Ctx, Kind, Measure, capitalized, mana_text};
use crate::cost::Chosen;
use crate::filter::Filter;
use crate::render::words::{counted, list, number};

impl Ctx {
    pub(super) fn craft_line(&mut self, ability: &Ability, reminder: bool) -> Option<String> {
        let materials = ability.craft_materials()?;
        let kind = Kind::Permanent;
        let noun = self.noun(materials.filter, kind);
        let named = match materials.measure {
            Measure::Count(1) => noun.singular(kind),
            Measure::Count(n) => counted(n, &noun.singular(kind), &noun.plural(kind)),
            // "Craft with one or more {5}" names no kind of object, so any will do.
            Measure::AtLeast(n) if matches!(materials.filter, Filter::Any) => {
                format!("{} or more", number(n))
            }
            Measure::AtLeast(n) => format!("{} or more {}", number(n), noun.plural(kind)),
            Measure::EachOf(kinds) => self.material_of_each(kinds, kind),
            Measure::TotalPower(_)
            | Measure::ForGeneric(_)
            | Measure::ForGenericX
            | Measure::ForMana
            | Measure::CardTypes(_)
            | Measure::UpTo(_)
            | Measure::ExactlyX
            | Measure::TotalManaValue(_)
            | Measure::ManaSymbols(..)
            | Measure::TotalManaValueX
            | Measure::DifferentNames(_)
            | Measure::SameName(_)
            | Measure::SharedColor(_)
            | Measure::SharedCreatureType(_)
            | Measure::All
            | Measure::HalfUp
            | Measure::TargetsManaValue => return None,
        };
        let named = without_permanents(named);
        let cost = ability.cost();
        let mana = mana_text(cost.mana);
        let keyword = format!("Craft with {named} {mana}");
        if !reminder {
            return Some(keyword);
        }
        let parts: Vec<String> = self
            .cost_actions(*cost)
            .iter()
            .map(|part| capitalized(part))
            .collect();
        Some(format!(
            "{keyword} ({mana}, {}: Return this card transformed under its owner's control. \
             Craft only as a sorcery.)",
            parts.join(", ")
        ))
    }
}

impl Ctx {
    /// "A Swamp and a Forest", where a cost takes one object of each of several kinds
    /// ([`Measure::EachOf`]). None for any other measure.
    pub(in crate::render) fn one_for_each_kind(
        &mut self,
        chosen: Chosen,
        kind: Kind,
    ) -> Option<String> {
        if let Measure::EachOf(kinds) = chosen.measure {
            Some(self.material_of_each(kinds, kind))
        } else {
            None
        }
    }

    /// "A Dinosaur, a Merfolk, a Pirate, and a Vampire".
    fn material_of_each(&mut self, filters: &[Filter], kind: Kind) -> String {
        let each: Vec<String> = (filters.iter())
            .map(|&filter| self.noun(filter, kind).indefinite(kind))
            .collect();
        list(&each, "and")
    }
}

/// "Four or more nonlands with activated abilities": a craft line names materials that a type is
/// left out of by that word alone, and not as "nonland permanents", since cards in a graveyard
/// are materials too.
fn without_permanents(named: String) -> String {
    if let Some((before, after)) = named.split_once(" permanents")
        && (before.rsplit(' ').next()).is_some_and(|word| word.starts_with("non"))
    {
        return format!("{before}s{after}");
    }
    named
}
