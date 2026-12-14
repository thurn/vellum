//! The const queries that list every [`Filter`] variant, apart from `filter.rs` so that a new
//! variant grows the enum and these matches without crossing the source file limit.

use super::{Filter, Stat, StatValue};

impl Filter {
    /// Whether this accepts at most one permanent of each player's: their Ring-bearer
    /// (CR 701.54e says each player has one at most), or a filter made with one. A trigger on
    /// such a creature attacking triggers at most once for a declaration of attackers.
    pub const fn at_most_one_each(&self) -> bool {
        if let Filter::All(filters) = self {
            let mut i = 0;
            while i < filters.len() {
                if filters[i].at_most_one_each() {
                    return true;
                }
                i += 1;
            }
        }
        matches!(self, Filter::RingBearer(_))
    }

    /// Whether this compares with the power of the object it is printed on
    /// ([`StatValue::SourcePower`]), itself or through a filter it is made of.
    pub const fn reads_source_power(&self) -> bool {
        match self {
            Filter::Stat { value, .. } => matches!(value, StatValue::SourcePower),
            Filter::Not(filter) => filter.reads_source_power(),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                let mut i = 0;
                while i < filters.len() {
                    if filters[i].reads_source_power() {
                        return true;
                    }
                    i += 1;
                }
                false
            }
            Filter::Any
            | Filter::Types(_)
            | Filter::Supertypes(_)
            | Filter::SubtypeWord(_)
            | Filter::ColorWords(_)
            | Filter::Colorless
            | Filter::Colored
            | Filter::Whose(_)
            | Filter::Owned(_)
            | Filter::Tapped
            | Filter::Attacking
            | Filter::Unblocked
            | Filter::Blocking
            | Filter::Blocked
            | Filter::EnteredThisTurn
            | Filter::AttackedThisTurn
            | Filter::WithCounter(_)
            | Filter::Token
            | Filter::Commander
            | Filter::Named(_)
            | Filter::SameNameAs(_)
            | Filter::HasChosenName
            | Filter::ManaCostIs(_)
            | Filter::Keywords(_)
            | Filter::Renowned
            | Filter::Unpaired
            | Filter::RingBearer(_)
            | Filter::FaceDown
            | Filter::Saddled
            | Filter::Targets { .. }
            | Filter::InZone(_) => false,
        }
    }

    /// Whether this reads whether an object is tapped ([`Filter::Tapped`]) or its power or
    /// toughness, itself or through a filter it is made of: what tapping permanents for mana
    /// can change about which objects pass, directly or through a continuous effect.
    pub const fn reads_tapped_or_size(&self) -> bool {
        match self {
            Filter::Tapped => true,
            Filter::Stat { stat, value, .. } => {
                !matches!(stat, Stat::ManaValue) || matches!(value, StatValue::SourcePower)
            }
            Filter::Not(filter) => filter.reads_tapped_or_size(),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                let mut i = 0;
                while i < filters.len() {
                    if filters[i].reads_tapped_or_size() {
                        return true;
                    }
                    i += 1;
                }
                false
            }
            Filter::Any
            | Filter::Types(_)
            | Filter::Supertypes(_)
            | Filter::SubtypeWord(_)
            | Filter::ColorWords(_)
            | Filter::Colorless
            | Filter::Colored
            | Filter::Whose(_)
            | Filter::Owned(_)
            | Filter::Attacking
            | Filter::Unblocked
            | Filter::Blocking
            | Filter::Blocked
            | Filter::EnteredThisTurn
            | Filter::AttackedThisTurn
            | Filter::WithCounter(_)
            | Filter::Token
            | Filter::Commander
            | Filter::Named(_)
            | Filter::SameNameAs(_)
            | Filter::HasChosenName
            | Filter::ManaCostIs(_)
            | Filter::Keywords(_)
            | Filter::Renowned
            | Filter::Unpaired
            | Filter::RingBearer(_)
            | Filter::FaceDown
            | Filter::Saddled
            | Filter::Targets { .. }
            | Filter::InZone(_) => false,
        }
    }

    /// The amount this compares a stat with ([`StatValue::Amount`]), itself or through a
    /// filter it is made of.
    pub const fn reads_amount(&self) -> Option<&'static crate::Amount> {
        match self {
            Filter::Stat { value, .. } => value.amount(),
            Filter::Not(filter) => filter.reads_amount(),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                let mut i = 0;
                while i < filters.len() {
                    if let Some(amount) = filters[i].reads_amount() {
                        return Some(amount);
                    }
                    i += 1;
                }
                None
            }
            Filter::Any
            | Filter::Types(_)
            | Filter::Supertypes(_)
            | Filter::SubtypeWord(_)
            | Filter::ColorWords(_)
            | Filter::Colorless
            | Filter::Colored
            | Filter::Whose(_)
            | Filter::Owned(_)
            | Filter::Tapped
            | Filter::Attacking
            | Filter::Unblocked
            | Filter::Blocking
            | Filter::Blocked
            | Filter::EnteredThisTurn
            | Filter::AttackedThisTurn
            | Filter::WithCounter(_)
            | Filter::Token
            | Filter::Commander
            | Filter::Named(_)
            | Filter::SameNameAs(_)
            | Filter::HasChosenName
            | Filter::ManaCostIs(_)
            | Filter::Keywords(_)
            | Filter::Renowned
            | Filter::Unpaired
            | Filter::RingBearer(_)
            | Filter::FaceDown
            | Filter::Saddled
            | Filter::Targets { .. }
            | Filter::InZone(_) => None,
        }
    }

    /// The filters required together, when this is a conjunction.
    pub(crate) const fn conjunction(self) -> Option<&'static [Filter]> {
        match self {
            Filter::All(filters) => Some(filters),
            Filter::Any
            | Filter::Types(_)
            | Filter::Supertypes(_)
            | Filter::SubtypeWord(_)
            | Filter::ColorWords(_)
            | Filter::Colorless
            | Filter::Colored
            | Filter::Whose(_)
            | Filter::Owned(_)
            | Filter::Attacking
            | Filter::Unblocked
            | Filter::Blocking
            | Filter::Blocked
            | Filter::EnteredThisTurn
            | Filter::AttackedThisTurn
            | Filter::WithCounter(_)
            | Filter::Tapped
            | Filter::Token
            | Filter::Commander
            | Filter::Named(_)
            | Filter::SameNameAs(_)
            | Filter::HasChosenName
            | Filter::Stat { .. }
            | Filter::ManaCostIs(_)
            | Filter::Keywords(_)
            | Filter::Not(_)
            | Filter::AnyOf(_)
            | Filter::Renowned
            | Filter::Unpaired
            | Filter::RingBearer(_)
            | Filter::FaceDown
            | Filter::Saddled
            | Filter::Targets { .. }
            | Filter::InZone(_) => None,
        }
    }

    /// Whether this compares names with other objects ([`Filter::SameNameAs`]) or with a
    /// chosen name ([`Filter::HasChosenName`]), itself or through a filter it is made of.
    pub const fn compares_names(&self) -> bool {
        match self {
            Filter::SameNameAs(_) | Filter::HasChosenName => true,
            Filter::Not(filter) => filter.compares_names(),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                let mut i = 0;
                while i < filters.len() {
                    if filters[i].compares_names() {
                        return true;
                    }
                    i += 1;
                }
                false
            }
            Filter::Any
            | Filter::Types(_)
            | Filter::Supertypes(_)
            | Filter::SubtypeWord(_)
            | Filter::ColorWords(_)
            | Filter::Colorless
            | Filter::Colored
            | Filter::Whose(_)
            | Filter::Owned(_)
            | Filter::Tapped
            | Filter::Attacking
            | Filter::Unblocked
            | Filter::Blocking
            | Filter::Blocked
            | Filter::EnteredThisTurn
            | Filter::AttackedThisTurn
            | Filter::WithCounter(_)
            | Filter::Token
            | Filter::Commander
            | Filter::Named(_)
            | Filter::Stat { .. }
            | Filter::ManaCostIs(_)
            | Filter::Keywords(_)
            | Filter::Renowned
            | Filter::Unpaired
            | Filter::RingBearer(_)
            | Filter::FaceDown
            | Filter::Saddled
            | Filter::Targets { .. }
            | Filter::InZone(_) => false,
        }
    }

    /// Whether this means something only a resolving spell or ability has
    /// ([`crate::Objects::needs_a_resolution`]): its X, or players that do.
    pub const fn needs_a_resolution(&self) -> bool {
        match self {
            Filter::Any
            | Filter::Types(_)
            | Filter::Supertypes(_)
            | Filter::SubtypeWord(_)
            | Filter::ColorWords(_)
            | Filter::Colorless
            | Filter::Colored
            | Filter::Attacking
            | Filter::Unblocked
            | Filter::Blocking
            | Filter::Blocked
            | Filter::EnteredThisTurn
            | Filter::AttackedThisTurn
            | Filter::WithCounter(_)
            | Filter::Tapped
            | Filter::Token
            | Filter::Commander
            | Filter::Named(_)
            | Filter::ManaCostIs(_)
            | Filter::Keywords(_)
            | Filter::Renowned
            | Filter::Unpaired
            | Filter::FaceDown
            | Filter::Saddled
            | Filter::Targets { .. }
            | Filter::InZone(_) => false,
            Filter::HasChosenName => true,
            Filter::SameNameAs(objects) => objects.needs_a_resolution(),
            Filter::Stat { value, .. } => match value {
                StatValue::X => true,
                StatValue::Amount(amount) => amount.needs_a_resolution(),
                StatValue::Number(_) | StatValue::SourcePower => false,
            },
            Filter::Whose(players) | Filter::Owned(players) | Filter::RingBearer(players) => {
                players.needs_a_resolution()
            }
            Filter::Not(filter) => filter.needs_a_resolution(),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                let mut i = 0;
                while i < filters.len() {
                    if filters[i].needs_a_resolution() {
                        return true;
                    }
                    i += 1;
                }
                false
            }
        }
    }

    /// Whether this asks what a spell or ability targets ([`Filter::Targets`]), itself or
    /// through a filter it is made of. The caller passes the slot of the filter's source as
    /// X, for "this creature".
    pub const fn reads_spell_targets(&self) -> bool {
        match self {
            Filter::Targets { .. } => true,
            Filter::Not(filter) => filter.reads_spell_targets(),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                let mut i = 0;
                while i < filters.len() {
                    if filters[i].reads_spell_targets() {
                        return true;
                    }
                    i += 1;
                }
                false
            }
            Filter::Any
            | Filter::Types(_)
            | Filter::Supertypes(_)
            | Filter::SubtypeWord(_)
            | Filter::ColorWords(_)
            | Filter::Colorless
            | Filter::Colored
            | Filter::Whose(_)
            | Filter::Owned(_)
            | Filter::Tapped
            | Filter::Attacking
            | Filter::Unblocked
            | Filter::Blocking
            | Filter::Blocked
            | Filter::EnteredThisTurn
            | Filter::AttackedThisTurn
            | Filter::WithCounter(_)
            | Filter::Token
            | Filter::Commander
            | Filter::Named(_)
            | Filter::SameNameAs(_)
            | Filter::HasChosenName
            | Filter::Stat { .. }
            | Filter::ManaCostIs(_)
            | Filter::Keywords(_)
            | Filter::Renowned
            | Filter::Unpaired
            | Filter::RingBearer(_)
            | Filter::FaceDown
            | Filter::Saddled
            | Filter::InZone(_) => false,
        }
    }
}
