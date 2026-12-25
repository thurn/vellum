//! Which cards may compare a characteristic with an amount: only where a reader evaluates it.
//!
//! Implements: none. Checks card definitions.

use core::cell::Cell;

use vellum_card::{Ability, Behavior, CardDef, Effect, Governed, Objects};

#[cfg(doc)]
use super::{Evaluate, Filter};
use super::{direct_equals_amount, equals_amount};

/// Whether every comparison "equal to" an amount ([`equals_amount`]) on `def` appears as a single direct term of a cast
/// trigger's subject filter, of the filter of a search, or of the set a "destroy each" instruction
/// names, or is the spells that an effect stops players casting
/// ([`Filter::is_mana_value_of_that_spell`]), whose number is kept as the effect begins. Only the
/// cast-trigger matcher, the search instructions and the resolution's reading of a set evaluate
/// its amount; everywhere else [`Evaluate::matches_x`] would silently compare against `x` (usually 0).
pub(crate) fn reads_mana_value_of(def: &CardDef) -> bool {
    let mut total = 0usize;
    def.filters(&mut |filter| {
        if equals_amount(filter) {
            total += 1;
        }
    });
    if total == 0 {
        return true;
    }
    let mut allowed = 0usize;
    for face in def.faces {
        for ability in face.abilities.iter().chain(face.grants) {
            allowed += instructions_for_amount(ability);
            allowed += stops_that_mana_value(ability);
            allowed += (ability.targets().iter())
                .map(|spec| direct_equals_amount(&spec.filter))
                .sum::<usize>();
            let Some(trigger) = ability.trigger() else {
                continue;
            };
            if !matches!(
                trigger.event,
                vellum_card::TriggerEvent::Casts
                    | vellum_card::TriggerEvent::CastsFrom(_)
                    | vellum_card::TriggerEvent::PlaysFrom { lands: false, .. }
            ) {
                continue;
            }
            if let vellum_card::Subject::A(filter) | vellum_card::Subject::Another(filter) =
                trigger.subject
            {
                let count = direct_equals_amount(&filter);
                if count > 1 {
                    return false;
                }
                allowed += count;
            }
        }
    }
    allowed == total
}

/// How many rule changes of `ability` stop players casting spells "with the same mana value as that
/// spell".
fn stops_that_mana_value(ability: &Ability) -> usize {
    let mut found = 0;
    let counted: Result<(), core::convert::Infallible> = ability.try_for_each_rule(|rule| {
        if let Governed::CastSpells(filter) = rule.what
            && filter.is_mana_value_of_that_spell()
        {
            found += 1;
        }
        Ok(())
    });
    counted.map_or(0, |()| found)
}

/// How many comparisons "equal to" an amount are terms of what the searches of `ability` find,
/// as "an artifact card with mana value equal to 1 plus the sacrificed artifact's mana value",
/// or of the permanents it destroys, as "each nonland permanent with mana value equal to the
/// number of oil counters" on its source.
fn instructions_for_amount(ability: &Ability) -> usize {
    let found = Cell::new(0);
    let count = |effect: &Effect| {
        effect.any(&|instruction| {
            if let Effect::Search { filter, .. }
            | Effect::SearchZones { filter, .. }
            | Effect::Destroy {
                objects: Objects::All { filter, .. },
                ..
            } = instruction
            {
                found.set(found.get() + direct_equals_amount(filter));
            }
            false
        });
    };
    if let Behavior::Data(effect) = ability.body() {
        count(effect);
    }
    if let Some(modal) = ability.modes() {
        modal.shared.into_iter().for_each(count);
        modal.modes.iter().for_each(|mode| count(mode.effect));
    }
    found.get()
}
