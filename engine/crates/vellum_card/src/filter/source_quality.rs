//! The filters that a protection ability can name as its quality.

use super::{Filter, Stat, StatValue};
use crate::{ChosenKind, Colors, Players, Subtype, Types, Words, Zone};

impl Filter {
    /// Whether this can be the quality of a protection ability ([`crate::Protection::From`]):
    /// what an object is, who controls it, that it is a spell or a permanent, or that it is a permanent with a
    /// kind of counter on it or a Ring-bearer, which no spell or card elsewhere is. The rules read the quality of a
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
                | Filter::ColorNotedInDraft(_)
                | Filter::CreatureTypeNotedInDraft(_)
                | Filter::CreatureTypeCountAtLeast(_)
                | Filter::Multicolored
                | Filter::InZone(Zone::Stack | Zone::Battlefield)
                | Filter::RingBearer(_)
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

    /// Whether an object with these `colors` and card `types`, and the subtypes `has` accepts,
    /// passes this, its color words and subtype words read through `words`. `None` if it asks for
    /// anything else, itself or through a filter it is made of. A spell that is not on the stack
    /// yet, and a copy of one, has all three to read
    /// ([`crate::Governed::CantBeTargetedByOpponentsSpells`]).
    #[allow(
        clippy::wildcard_enum_match_arm,
        reason = "a new filter is not read of these qualities until it is named here"
    )]
    pub fn accepts_qualities(
        &self,
        (colors, types): (Colors, Types),
        has: &dyn Fn(Subtype) -> bool,
        words: &Words,
    ) -> Option<bool> {
        let passes = |filter: &Filter| filter.accepts_qualities((colors, types), has, words);
        // Every filter is asked, so that `None` never depends on the object.
        Some(match self {
            Filter::Any => true,
            Filter::Types(any) => types.intersects(*any),
            Filter::SubtypeWord(word) => has(word.read(words)),
            Filter::ColorWords(any) => colors.intersects(any.read(words)),
            Filter::Colorless => colors.is_empty(),
            Filter::Colored => !colors.is_empty(),
            Filter::Multicolored => colors.is_multicolored(),
            Filter::Not(filter) => !passes(filter)?,
            Filter::All(filters) => filters
                .iter()
                .try_fold(true, |all, filter| Some(passes(filter)? && all))?,
            Filter::AnyOf(filters) => filters
                .iter()
                .try_fold(false, |any, filter| Some(passes(filter)? || any))?,
            _ => return None,
        })
    }

    /// Whether this asks for an object with the same name as the ability's source, itself or through a
    /// filter it is made of: "another creature with the same name". The matcher of a trigger's
    /// subject compares the two names.
    pub fn compares_own_name(&self) -> bool {
        if let Filter::Not(filter) = self {
            filter.compares_own_name()
        } else if let Filter::All(filters) | Filter::AnyOf(filters) = self {
            filters.iter().any(Self::compares_own_name)
        } else {
            matches!(self, Filter::SameNameAs(crate::Objects::This))
        }
    }

    /// Whether this asks for a creature type in common with the ability's source
    /// ([`Filter::SharesCreatureTypeWithThis`]), itself or through a filter it is made of. The
    /// reader passes the source's slot as X, without which nothing passes.
    pub const fn shares_type_with_source(&self) -> bool {
        if let Filter::Not(filter) = self {
            return filter.shares_type_with_source();
        }
        if let Filter::All(filters) | Filter::AnyOf(filters) = self {
            let mut i = 0;
            while i < filters.len() {
                if filters[i].shares_type_with_source() {
                    return true;
                }
                i += 1;
            }
            return false;
        }
        matches!(self, Filter::SharesCreatureTypeWithThis)
    }

    /// Whether this quality of a source that has left the battlefield is known only from what that last
    /// was (see CR 608.2h), itself or through a filter it is made of: a counter on it, that it was a
    /// permanent, how many creature types it had, or its mana value, which a copy takes from what it
    /// copied and a spell from its X. The card it became doesn't say.
    pub fn is_lost_by_leaving(&self) -> bool {
        if let Filter::Not(filter) = self {
            filter.is_lost_by_leaving()
        } else if let Filter::All(filters) | Filter::AnyOf(filters) = self {
            filters.iter().any(Self::is_lost_by_leaving)
        } else {
            self.asks_for_counters()
                || matches!(
                    self,
                    Filter::InZone(Zone::Battlefield)
                        | Filter::CreatureTypeCountAtLeast(_)
                        | Filter::Chosen(ChosenKind::Parity)
                        | Filter::ChosenNumberIs([Stat::ManaValue])
                        | Filter::Stat {
                            stat: Stat::ManaValue,
                            ..
                        }
                )
        }
    }

    /// Whether this asks for a counter on an object, itself or through a filter it is made of.
    pub fn asks_for_counters(&self) -> bool {
        if let Filter::Not(filter) = self {
            filter.asks_for_counters()
        } else if let Filter::All(filters) | Filter::AnyOf(filters) = self {
            filters.iter().any(Self::asks_for_counters)
        } else {
            matches!(self, Filter::WithCounter(_) | Filter::CountersAtLeast(..))
        }
    }
}
