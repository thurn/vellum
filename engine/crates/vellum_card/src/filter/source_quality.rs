//! The filters that a protection ability can name as its quality.

use super::{Filter, Stat, StatValue};
use crate::{ChosenKind, Players, Zone};

impl Filter {
    /// Whether this can be the quality of a protection ability ([`crate::Protection::From`]):
    /// what an object is, who controls it, that it is a spell, or that it is a permanent with a
    /// kind of counter on it, which no spell or card elsewhere is. The rules read the quality of a
    /// spell that is being cast, of a permanent, and of a source that has left the battlefield
    /// alike, and any other filter would mean nothing of one of them.
    pub const fn is_source_quality(&self) -> bool {
        if let Filter::Not(filter) = self {
            return filter.is_source_quality();
        }
        if let Filter::All(filters) | Filter::AnyOf(filters) = self {
            let mut i = 0;
            while i < filters.len() {
                if !filters[i].is_source_quality() {
                    return false;
                }
                i += 1;
            }
            return true;
        }
        matches!(
            self,
            Filter::Any
                | Filter::Types(_)
                | Filter::Supertypes(_)
                | Filter::SubtypeWord(_)
                | Filter::ColorWords(_)
                | Filter::Colorless
                | Filter::WithCounter(Some(_))
                | Filter::Colored
                | Filter::Multicolored
                | Filter::InZone(Zone::Stack)
                | Filter::Whose(Players::EachOpponent | Players::Chosen)
                | Filter::Chosen(
                    ChosenKind::CardType | ChosenKind::CreatureType | ChosenKind::Parity
                )
                | Filter::ChosenNumberIs([Stat::ManaValue])
                | Filter::Stat {
                    stat: Stat::ManaValue,
                    value: StatValue::Number(_) | StatValue::Odd | StatValue::Even,
                    ..
                }
        )
    }

    /// Whether this asks for a counter on an object, itself or through a filter it is made of.
    pub fn asks_for_counters(&self) -> bool {
        if let Filter::Not(filter) = self {
            filter.asks_for_counters()
        } else if let Filter::All(filters) | Filter::AnyOf(filters) = self {
            filters.iter().any(Self::asks_for_counters)
        } else {
            matches!(self, Filter::WithCounter(_))
        }
    }
}
