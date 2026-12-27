//! What the opponents can't do with spells and creatures of odd or even mana values.

use super::super::Ctx;
use super::super::filters::{Kind, Noun};
use crate::continuous::{Governed, RuleChange, When};
use crate::effect::{Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::{Stat, StatValue, Types};

impl Ctx {
    /// "Your opponents can't cast spells with even mana values" and "your opponents can't block
    /// with creatures with even mana values", each a rule that asks nothing else of the spells or
    /// the creatures.
    pub(super) fn parity_restriction(&mut self, rule: &RuleChange) -> Option<String> {
        if rule.when != When::Never {
            return None;
        }
        match (rule.what, rule.players) {
            (Governed::CastSpells(filter), Players::EachOpponent) => {
                let parity = parity_of(filter)?;
                let spells = Noun::default().plural(Kind::Spell);
                Some(format!(
                    "your opponents can't cast {spells} with {parity} mana values"
                ))
            }
            // The rule is for the creature's controller, whom its filter names.
            (
                Governed::Block(Objects::All {
                    zone: Zone::Battlefield,
                    filter:
                        Filter::All(
                            &[
                                creatures @ Filter::Types(Types::CREATURE),
                                Filter::Whose(&Players::EachOpponent),
                                filter,
                            ],
                        ),
                }),
                Players::You,
            ) => {
                let parity = parity_of(filter)?;
                let creatures = self
                    .noun(creatures, Kind::Permanent)
                    .plural(Kind::Permanent);
                Some(format!(
                    "your opponents can't block with {creatures} with {parity} mana values"
                ))
            }
            _ => None,
        }
    }
}

/// "Odd" or "even", of a filter that asks only which of them a mana value is.
const fn parity_of(filter: Filter) -> Option<&'static str> {
    match filter {
        Filter::Stat {
            stat: Stat::ManaValue,
            value: StatValue::Odd,
            ..
        } => Some("odd"),
        Filter::Stat {
            stat: Stat::ManaValue,
            value: StatValue::Even,
            ..
        } => Some("even"),
        _ => None,
    }
}
