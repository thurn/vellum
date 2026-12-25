//! The const queries that list every [`Filter`] variant, apart from `filter.rs` so that a new
//! variant grows the enum and these matches without crossing the source file limit.

use super::{Filter, Stat, StatValue};
use crate::ChosenKind;
use crate::effect::Players;

impl Filter {
    /// Whether everything that passes this passes `part` because this says it outright: it is
    /// `part`, or all of several filters one of which says it.
    pub fn requires(&self, part: Filter) -> bool {
        *self == part || matches!(self, Filter::All(all) if all.iter().any(|f| f.requires(part)))
    }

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

    /// Whether this reads whether an object is tapped ([`Filter::Tapped`]) or its power or
    /// toughness, itself or through a filter it is made of: what tapping permanents for mana
    /// can change about which objects pass, directly or through a continuous effect.
    pub const fn reads_tapped_or_size(&self) -> bool {
        match self {
            Filter::Tapped => true,
            Filter::Stat { stat, value, .. } => {
                !matches!(stat, Stat::ManaValue)
                    || matches!(
                        value,
                        StatValue::SourcePower | StatValue::OwnPower | StatValue::BasePower
                    )
            }
            Filter::Not(filter) | Filter::EquippedWith(filter) => filter.reads_tapped_or_size(),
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
            | Filter::Historic
            | Filter::SubtypeWord(_)
            | Filter::ColorWords(_)
            | Filter::Colorless
            | Filter::SharesColorWithThis
            | Filter::Colored
            | Filter::Whose(_)
            | Filter::Owned(_)
            | Filter::OwnedByController
            | Filter::Attacking
            | Filter::AttackingYouOrYourPlaneswalkers
            | Filter::AttackingPlayer(_)
            | Filter::Unblocked
            | Filter::Blocking
            | Filter::Blocked
            | Filter::EnteredThisTurn
            | Filter::PutIntoGraveyardThisTurn
            | Filter::DealtDamageThisTurn
            | Filter::HasDealtDamage
            | Filter::DealtDamageAsSourceThisTurn
            | Filter::AttackedThisCombat
            | Filter::AttackedThisTurn
            | Filter::WithCounter(_)
            | Filter::Token
            | Filter::Commander
            | Filter::Named(_)
            | Filter::SameNameAs(_)
            | Filter::AttachedTo(_)
            | Filter::InCombatWith(..)
            | Filter::OneOf(_)
            | Filter::Chosen(_)
            | Filter::ManaCostIs(_)
            | Filter::ManaCostHasX
            | Filter::Keywords(_)
            | Filter::HasWarp
            | Filter::Warped
            | Filter::Renowned
            | Filter::Suspected
            | Filter::GreatestOfController(..)
            | Filter::SharesNameWithAnother(_)
            | Filter::Unpaired
            | Filter::RingBearer(_)
            | Filter::FaceDown
            | Filter::Nameless
            | Filter::Saddled
            | Filter::HasFlashback
            | Filter::HasDisguise
            | Filter::HasAdventure
            | Filter::Modal
            | Filter::CrewedByThisThisTurn
            | Filter::CrewedOrSaddledThisThisTurn
            | Filter::DealtDamageByThisThisTurn
            | Filter::Modified
            | Filter::Equipped
            | Filter::Enchanted { .. }
            | Filter::EnchantedByYou
            | Filter::Multicolored
            | Filter::SharesCreatureTypeWithThis
            | Filter::HasActivatedAbility
            | Filter::NoAbilities
            | Filter::Targets { .. }
            | Filter::InZone(_) => false,
        }
    }

    /// Whether this compares a stat with the mana spent to cast the object it is printed on.
    pub const fn reads_mana_spent(&self) -> bool {
        matches!(
            self.reads_amount(),
            Some(crate::Amount::ManaSpent(crate::Objects::This))
        )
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
            | Filter::Historic
            | Filter::SubtypeWord(_)
            | Filter::ColorWords(_)
            | Filter::Colorless
            | Filter::SharesColorWithThis
            | Filter::Colored
            | Filter::Whose(_)
            | Filter::Owned(_)
            | Filter::OwnedByController
            | Filter::Tapped
            | Filter::Attacking
            | Filter::AttackingYouOrYourPlaneswalkers
            | Filter::AttackingPlayer(_)
            | Filter::Unblocked
            | Filter::Blocking
            | Filter::Blocked
            | Filter::EnteredThisTurn
            | Filter::PutIntoGraveyardThisTurn
            | Filter::DealtDamageThisTurn
            | Filter::HasDealtDamage
            | Filter::DealtDamageAsSourceThisTurn
            | Filter::AttackedThisCombat
            | Filter::AttackedThisTurn
            | Filter::WithCounter(_)
            | Filter::Token
            | Filter::Commander
            | Filter::Named(_)
            | Filter::SameNameAs(_)
            | Filter::AttachedTo(_)
            | Filter::InCombatWith(..)
            | Filter::OneOf(_)
            | Filter::Chosen(_)
            | Filter::ManaCostIs(_)
            | Filter::ManaCostHasX
            | Filter::Keywords(_)
            | Filter::HasWarp
            | Filter::Warped
            | Filter::Renowned
            | Filter::Suspected
            | Filter::GreatestOfController(..)
            | Filter::SharesNameWithAnother(_)
            | Filter::Unpaired
            | Filter::RingBearer(_)
            | Filter::FaceDown
            | Filter::Nameless
            | Filter::Saddled
            | Filter::HasFlashback
            | Filter::HasDisguise
            | Filter::HasAdventure
            | Filter::Modal
            | Filter::CrewedByThisThisTurn
            | Filter::CrewedOrSaddledThisThisTurn
            | Filter::DealtDamageByThisThisTurn
            | Filter::Modified
            | Filter::Equipped
            | Filter::EquippedWith(_)
            | Filter::Enchanted { .. }
            | Filter::EnchantedByYou
            | Filter::Multicolored
            | Filter::SharesCreatureTypeWithThis
            | Filter::HasActivatedAbility
            | Filter::NoAbilities
            | Filter::Targets { .. }
            | Filter::InZone(_) => None,
        }
    }

    /// The filters required together, when this is a conjunction.
    pub const fn conjunction(self) -> Option<&'static [Filter]> {
        match self {
            Filter::All(filters) => Some(filters),
            Filter::Any
            | Filter::Types(_)
            | Filter::Supertypes(_)
            | Filter::Historic
            | Filter::SubtypeWord(_)
            | Filter::ColorWords(_)
            | Filter::Colorless
            | Filter::SharesColorWithThis
            | Filter::Colored
            | Filter::Whose(_)
            | Filter::Owned(_)
            | Filter::OwnedByController
            | Filter::Attacking
            | Filter::AttackingYouOrYourPlaneswalkers
            | Filter::AttackingPlayer(_)
            | Filter::Unblocked
            | Filter::Blocking
            | Filter::Blocked
            | Filter::EnteredThisTurn
            | Filter::PutIntoGraveyardThisTurn
            | Filter::DealtDamageThisTurn
            | Filter::HasDealtDamage
            | Filter::DealtDamageAsSourceThisTurn
            | Filter::AttackedThisCombat
            | Filter::AttackedThisTurn
            | Filter::WithCounter(_)
            | Filter::Tapped
            | Filter::Token
            | Filter::Commander
            | Filter::Named(_)
            | Filter::SameNameAs(_)
            | Filter::AttachedTo(_)
            | Filter::InCombatWith(..)
            | Filter::OneOf(_)
            | Filter::Chosen(_)
            | Filter::Stat { .. }
            | Filter::ManaCostIs(_)
            | Filter::ManaCostHasX
            | Filter::Keywords(_)
            | Filter::Not(_)
            | Filter::AnyOf(_)
            | Filter::HasWarp
            | Filter::Warped
            | Filter::Renowned
            | Filter::Suspected
            | Filter::GreatestOfController(..)
            | Filter::SharesNameWithAnother(_)
            | Filter::Unpaired
            | Filter::RingBearer(_)
            | Filter::FaceDown
            | Filter::Nameless
            | Filter::Saddled
            | Filter::HasFlashback
            | Filter::HasDisguise
            | Filter::HasAdventure
            | Filter::Modal
            | Filter::CrewedByThisThisTurn
            | Filter::CrewedOrSaddledThisThisTurn
            | Filter::DealtDamageByThisThisTurn
            | Filter::Modified
            | Filter::Equipped
            | Filter::EquippedWith(_)
            | Filter::Enchanted { .. }
            | Filter::EnchantedByYou
            | Filter::Multicolored
            | Filter::SharesCreatureTypeWithThis
            | Filter::HasActivatedAbility
            | Filter::NoAbilities
            | Filter::Targets { .. }
            | Filter::InZone(_) => None,
        }
    }

    /// Whether this names other objects of the resolution ([`Filter::SameNameAs`],
    /// [`Filter::OneOf`], [`Filter::AttachedTo`]) or compares names with a
    /// chosen name ([`Filter::Chosen`] of [`ChosenKind::CardName`]), itself or through a filter
    /// it is made of.
    pub const fn compares_names(&self) -> bool {
        match self {
            Filter::SameNameAs(_)
            | Filter::OneOf(_)
            | Filter::AttachedTo(_)
            | Filter::InCombatWith(..)
            | Filter::Chosen(ChosenKind::CardName) => true,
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
            Filter::Chosen(_)
            | Filter::Any
            | Filter::Types(_)
            | Filter::Supertypes(_)
            | Filter::Historic
            | Filter::SubtypeWord(_)
            | Filter::ColorWords(_)
            | Filter::Colorless
            | Filter::SharesColorWithThis
            | Filter::Colored
            | Filter::Whose(_)
            | Filter::Owned(_)
            | Filter::OwnedByController
            | Filter::Tapped
            | Filter::Attacking
            | Filter::AttackingYouOrYourPlaneswalkers
            | Filter::AttackingPlayer(_)
            | Filter::Unblocked
            | Filter::Blocking
            | Filter::Blocked
            | Filter::EnteredThisTurn
            | Filter::PutIntoGraveyardThisTurn
            | Filter::DealtDamageThisTurn
            | Filter::HasDealtDamage
            | Filter::DealtDamageAsSourceThisTurn
            | Filter::AttackedThisCombat
            | Filter::AttackedThisTurn
            | Filter::WithCounter(_)
            | Filter::Token
            | Filter::Commander
            | Filter::Named(_)
            | Filter::Stat { .. }
            | Filter::ManaCostIs(_)
            | Filter::ManaCostHasX
            | Filter::Keywords(_)
            | Filter::HasWarp
            | Filter::Warped
            | Filter::Renowned
            | Filter::Suspected
            | Filter::GreatestOfController(..)
            | Filter::SharesNameWithAnother(_)
            | Filter::Unpaired
            | Filter::RingBearer(_)
            | Filter::FaceDown
            | Filter::Nameless
            | Filter::Saddled
            | Filter::HasFlashback
            | Filter::HasDisguise
            | Filter::HasAdventure
            | Filter::Modal
            | Filter::CrewedByThisThisTurn
            | Filter::CrewedOrSaddledThisThisTurn
            | Filter::DealtDamageByThisThisTurn
            | Filter::Modified
            | Filter::Equipped
            | Filter::EquippedWith(_)
            | Filter::Enchanted { .. }
            | Filter::EnchantedByYou
            | Filter::Multicolored
            | Filter::SharesCreatureTypeWithThis
            | Filter::HasActivatedAbility
            | Filter::NoAbilities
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
            | Filter::Historic
            | Filter::SubtypeWord(_)
            | Filter::ColorWords(_)
            | Filter::Colorless
            | Filter::SharesColorWithThis
            | Filter::Colored
            | Filter::OwnedByController
            | Filter::Attacking
            | Filter::AttackingYouOrYourPlaneswalkers
            | Filter::Unblocked
            | Filter::Blocking
            | Filter::Blocked
            | Filter::EnteredThisTurn
            | Filter::PutIntoGraveyardThisTurn
            | Filter::DealtDamageThisTurn
            | Filter::HasDealtDamage
            | Filter::DealtDamageAsSourceThisTurn
            | Filter::AttackedThisCombat
            | Filter::AttackedThisTurn
            | Filter::WithCounter(_)
            | Filter::Tapped
            | Filter::Token
            | Filter::Commander
            | Filter::Named(_)
            | Filter::ManaCostIs(_)
            | Filter::ManaCostHasX
            | Filter::Keywords(_)
            | Filter::HasWarp
            | Filter::Warped
            | Filter::Renowned
            | Filter::Suspected
            | Filter::GreatestOfController(..)
            | Filter::SharesNameWithAnother(_)
            | Filter::Unpaired
            | Filter::FaceDown
            | Filter::Nameless
            | Filter::Saddled
            | Filter::HasFlashback
            | Filter::HasDisguise
            | Filter::HasAdventure
            | Filter::Modal
            | Filter::CrewedByThisThisTurn
            | Filter::DealtDamageByThisThisTurn
            | Filter::Modified
            | Filter::Equipped
            | Filter::EquippedWith(_)
            | Filter::Enchanted { .. }
            | Filter::EnchantedByYou
            | Filter::Multicolored
            | Filter::SharesCreatureTypeWithThis
            | Filter::HasActivatedAbility
            | Filter::NoAbilities
            | Filter::Targets { .. }
            | Filter::InZone(_) => false,
            // Its reader passes the source of the resolving ability, or of the one that targets.
            Filter::CrewedOrSaddledThisThisTurn => true,
            // A chosen name is offered and compared only by a resolution; every other chosen
            // value is remembered by the permanent too, and read where the filter is.
            Filter::Chosen(kind) => matches!(kind, ChosenKind::CardName),
            Filter::SameNameAs(objects)
            | Filter::OneOf(objects)
            | Filter::AttachedTo(objects)
            | Filter::InCombatWith(_, objects) => objects.needs_a_resolution(),
            Filter::Stat { value, .. } => match value {
                StatValue::X | StatValue::XPlus(_) => true,
                StatValue::Amount(amount) => amount.needs_a_resolution(),
                StatValue::Number(_)
                | StatValue::SourcePower
                | StatValue::OwnPower
                | StatValue::BasePower => false,
            },
            Filter::Whose(players)
            | Filter::Owned(players)
            | Filter::RingBearer(players)
            | Filter::AttackingPlayer(players) => players.needs_a_resolution(),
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

    /// Whether it asks for "defending player's" objects ([`Players::DefendingPlayer`]), as only
    /// an attack trigger's target may: the reader passes the recorded player, plus one, as X.
    pub fn reads_defending_player(&self) -> bool {
        if let Filter::All(filters) | Filter::AnyOf(filters) = self {
            return filters.iter().any(Filter::reads_defending_player);
        }
        matches!(
            self,
            Filter::Whose(Players::DefendingPlayer) | Filter::Owned(Players::DefendingPlayer)
        )
    }

    /// Whether it refuses what the ability's source is attached to, as "any other target" does
    /// beside "enchanted creature deals damage": `Not(&OneOf(&Objects::AttachedTo))`. A target
    /// spec reads it of its source; no filter evaluation knows what that is attached to.
    pub fn excludes_attached_host(&self) -> bool {
        if let Filter::All(filters) = self {
            return filters.iter().any(Filter::excludes_attached_host);
        }
        matches!(self, Filter::Not(Filter::OneOf(crate::Objects::AttachedTo)))
    }

    /// Whether this reads a value its source chose ([`Filter::Chosen`]) or the chosen player
    /// (`Filter::Whose(&Players::Chosen)`, `Filter::Owned(&Players::Chosen)`), itself or
    /// through a filter it is made of: its reader passes the chosen value as X.
    pub const fn reads_chosen(&self) -> bool {
        match self {
            Filter::Chosen(_) | Filter::Whose(Players::Chosen) | Filter::Owned(Players::Chosen) => {
                true
            }
            Filter::Not(filter) => filter.reads_chosen(),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                let mut i = 0;
                while i < filters.len() {
                    if filters[i].reads_chosen() {
                        return true;
                    }
                    i += 1;
                }
                false
            }
            Filter::Whose(_)
            | Filter::Owned(_)
            | Filter::OwnedByController
            | Filter::Any
            | Filter::Types(_)
            | Filter::Supertypes(_)
            | Filter::Historic
            | Filter::SubtypeWord(_)
            | Filter::ColorWords(_)
            | Filter::Colorless
            | Filter::SharesColorWithThis
            | Filter::Colored
            | Filter::Tapped
            | Filter::Attacking
            | Filter::AttackingYouOrYourPlaneswalkers
            | Filter::AttackingPlayer(_)
            | Filter::Unblocked
            | Filter::Blocking
            | Filter::Blocked
            | Filter::EnteredThisTurn
            | Filter::PutIntoGraveyardThisTurn
            | Filter::DealtDamageThisTurn
            | Filter::HasDealtDamage
            | Filter::DealtDamageAsSourceThisTurn
            | Filter::AttackedThisCombat
            | Filter::AttackedThisTurn
            | Filter::WithCounter(_)
            | Filter::Token
            | Filter::Commander
            | Filter::Named(_)
            | Filter::SameNameAs(_)
            | Filter::AttachedTo(_)
            | Filter::InCombatWith(..)
            | Filter::OneOf(_)
            | Filter::Stat { .. }
            | Filter::ManaCostIs(_)
            | Filter::ManaCostHasX
            | Filter::Keywords(_)
            | Filter::HasWarp
            | Filter::Warped
            | Filter::Renowned
            | Filter::Suspected
            | Filter::GreatestOfController(..)
            | Filter::SharesNameWithAnother(_)
            | Filter::Unpaired
            | Filter::RingBearer(_)
            | Filter::FaceDown
            | Filter::Nameless
            | Filter::Saddled
            | Filter::HasFlashback
            | Filter::HasDisguise
            | Filter::HasAdventure
            | Filter::Modal
            | Filter::CrewedByThisThisTurn
            | Filter::CrewedOrSaddledThisThisTurn
            | Filter::DealtDamageByThisThisTurn
            | Filter::Modified
            | Filter::Equipped
            | Filter::EquippedWith(_)
            | Filter::Enchanted { .. }
            | Filter::EnchantedByYou
            | Filter::Multicolored
            | Filter::SharesCreatureTypeWithThis
            | Filter::HasActivatedAbility
            | Filter::NoAbilities
            | Filter::Targets { .. }
            | Filter::InZone(_) => false,
        }
    }

    /// The kind of the chosen value this reads ([`Filter::Chosen`]), the first one found
    /// itself or through a filter it is made of. A chosen player is no [`Filter::Chosen`].
    pub const fn chosen_kind(&self) -> Option<ChosenKind> {
        match self {
            Filter::Chosen(kind) => Some(*kind),
            Filter::Not(filter) => filter.chosen_kind(),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                let mut i = 0;
                while i < filters.len() {
                    if let Some(kind) = filters[i].chosen_kind() {
                        return Some(kind);
                    }
                    i += 1;
                }
                None
            }
            Filter::Whose(_)
            | Filter::Owned(_)
            | Filter::OwnedByController
            | Filter::Any
            | Filter::Types(_)
            | Filter::Supertypes(_)
            | Filter::Historic
            | Filter::SubtypeWord(_)
            | Filter::ColorWords(_)
            | Filter::Colorless
            | Filter::SharesColorWithThis
            | Filter::Colored
            | Filter::Tapped
            | Filter::Attacking
            | Filter::AttackingYouOrYourPlaneswalkers
            | Filter::AttackingPlayer(_)
            | Filter::Unblocked
            | Filter::Blocking
            | Filter::Blocked
            | Filter::EnteredThisTurn
            | Filter::PutIntoGraveyardThisTurn
            | Filter::DealtDamageThisTurn
            | Filter::HasDealtDamage
            | Filter::DealtDamageAsSourceThisTurn
            | Filter::AttackedThisCombat
            | Filter::AttackedThisTurn
            | Filter::WithCounter(_)
            | Filter::Token
            | Filter::Commander
            | Filter::Named(_)
            | Filter::SameNameAs(_)
            | Filter::AttachedTo(_)
            | Filter::InCombatWith(..)
            | Filter::OneOf(_)
            | Filter::Stat { .. }
            | Filter::ManaCostIs(_)
            | Filter::ManaCostHasX
            | Filter::Keywords(_)
            | Filter::HasWarp
            | Filter::Warped
            | Filter::Renowned
            | Filter::Suspected
            | Filter::GreatestOfController(..)
            | Filter::SharesNameWithAnother(_)
            | Filter::Unpaired
            | Filter::RingBearer(_)
            | Filter::FaceDown
            | Filter::Nameless
            | Filter::Saddled
            | Filter::HasFlashback
            | Filter::HasDisguise
            | Filter::HasAdventure
            | Filter::Modal
            | Filter::CrewedByThisThisTurn
            | Filter::CrewedOrSaddledThisThisTurn
            | Filter::DealtDamageByThisThisTurn
            | Filter::Modified
            | Filter::Equipped
            | Filter::EquippedWith(_)
            | Filter::Enchanted { .. }
            | Filter::EnchantedByYou
            | Filter::Multicolored
            | Filter::SharesCreatureTypeWithThis
            | Filter::HasActivatedAbility
            | Filter::NoAbilities
            | Filter::Targets { .. }
            | Filter::InZone(_) => None,
        }
    }

    /// How many chosen values this reads as X ([`Filter::reads_chosen`]), itself or through
    /// the filters it is made of: a chosen name is compared by its reader and counts none
    /// (`check`'s `Malformed::ChosenValues`).
    pub const fn chosen_values(&self) -> usize {
        match self {
            Filter::Chosen(ChosenKind::CardName) => 0,
            Filter::Chosen(_) | Filter::Whose(Players::Chosen) | Filter::Owned(Players::Chosen) => {
                1
            }
            Filter::Not(filter) => filter.chosen_values(),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                let mut total = 0;
                let mut i = 0;
                while i < filters.len() {
                    total += filters[i].chosen_values();
                    i += 1;
                }
                total
            }
            Filter::Whose(_)
            | Filter::Owned(_)
            | Filter::OwnedByController
            | Filter::Any
            | Filter::Types(_)
            | Filter::Supertypes(_)
            | Filter::Historic
            | Filter::SubtypeWord(_)
            | Filter::ColorWords(_)
            | Filter::Colorless
            | Filter::SharesColorWithThis
            | Filter::Colored
            | Filter::Tapped
            | Filter::Attacking
            | Filter::AttackingYouOrYourPlaneswalkers
            | Filter::AttackingPlayer(_)
            | Filter::Unblocked
            | Filter::Blocking
            | Filter::Blocked
            | Filter::EnteredThisTurn
            | Filter::PutIntoGraveyardThisTurn
            | Filter::DealtDamageThisTurn
            | Filter::HasDealtDamage
            | Filter::DealtDamageAsSourceThisTurn
            | Filter::AttackedThisCombat
            | Filter::AttackedThisTurn
            | Filter::WithCounter(_)
            | Filter::Token
            | Filter::Commander
            | Filter::Named(_)
            | Filter::SameNameAs(_)
            | Filter::AttachedTo(_)
            | Filter::InCombatWith(..)
            | Filter::OneOf(_)
            | Filter::Stat { .. }
            | Filter::ManaCostIs(_)
            | Filter::ManaCostHasX
            | Filter::Keywords(_)
            | Filter::HasWarp
            | Filter::Warped
            | Filter::Renowned
            | Filter::Suspected
            | Filter::GreatestOfController(..)
            | Filter::SharesNameWithAnother(_)
            | Filter::Unpaired
            | Filter::RingBearer(_)
            | Filter::FaceDown
            | Filter::Nameless
            | Filter::Saddled
            | Filter::HasFlashback
            | Filter::HasDisguise
            | Filter::HasAdventure
            | Filter::Modal
            | Filter::CrewedByThisThisTurn
            | Filter::CrewedOrSaddledThisThisTurn
            | Filter::DealtDamageByThisThisTurn
            | Filter::Modified
            | Filter::Equipped
            | Filter::EquippedWith(_)
            | Filter::Enchanted { .. }
            | Filter::EnchantedByYou
            | Filter::Multicolored
            | Filter::SharesCreatureTypeWithThis
            | Filter::HasActivatedAbility
            | Filter::NoAbilities
            | Filter::Targets { .. }
            | Filter::InZone(_) => 0,
        }
    }

    /// Whether this is or has a [`Filter::Chosen`] of a player or a word, which are no
    /// characteristics (`check`'s `Malformed::ChosenValues`).
    pub const fn chooses_no_characteristic(&self) -> bool {
        match self {
            Filter::Chosen(kind) => matches!(
                kind,
                ChosenKind::Player | ChosenKind::Opponent | ChosenKind::Word
            ),
            Filter::Not(filter) => filter.chooses_no_characteristic(),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                let mut i = 0;
                while i < filters.len() {
                    if filters[i].chooses_no_characteristic() {
                        return true;
                    }
                    i += 1;
                }
                false
            }
            Filter::Whose(_)
            | Filter::Owned(_)
            | Filter::OwnedByController
            | Filter::Any
            | Filter::Types(_)
            | Filter::Supertypes(_)
            | Filter::Historic
            | Filter::SubtypeWord(_)
            | Filter::ColorWords(_)
            | Filter::Colorless
            | Filter::SharesColorWithThis
            | Filter::Colored
            | Filter::Tapped
            | Filter::Attacking
            | Filter::AttackingYouOrYourPlaneswalkers
            | Filter::AttackingPlayer(_)
            | Filter::Unblocked
            | Filter::Blocking
            | Filter::Blocked
            | Filter::EnteredThisTurn
            | Filter::PutIntoGraveyardThisTurn
            | Filter::DealtDamageThisTurn
            | Filter::HasDealtDamage
            | Filter::DealtDamageAsSourceThisTurn
            | Filter::AttackedThisCombat
            | Filter::AttackedThisTurn
            | Filter::WithCounter(_)
            | Filter::Token
            | Filter::Commander
            | Filter::Named(_)
            | Filter::SameNameAs(_)
            | Filter::AttachedTo(_)
            | Filter::InCombatWith(..)
            | Filter::OneOf(_)
            | Filter::Stat { .. }
            | Filter::ManaCostIs(_)
            | Filter::ManaCostHasX
            | Filter::Keywords(_)
            | Filter::HasWarp
            | Filter::Warped
            | Filter::Renowned
            | Filter::Suspected
            | Filter::GreatestOfController(..)
            | Filter::SharesNameWithAnother(_)
            | Filter::Unpaired
            | Filter::RingBearer(_)
            | Filter::FaceDown
            | Filter::Nameless
            | Filter::Saddled
            | Filter::HasFlashback
            | Filter::HasDisguise
            | Filter::HasAdventure
            | Filter::Modal
            | Filter::CrewedByThisThisTurn
            | Filter::CrewedOrSaddledThisThisTurn
            | Filter::DealtDamageByThisThisTurn
            | Filter::Modified
            | Filter::Equipped
            | Filter::EquippedWith(_)
            | Filter::Enchanted { .. }
            | Filter::EnchantedByYou
            | Filter::Multicolored
            | Filter::SharesCreatureTypeWithThis
            | Filter::HasActivatedAbility
            | Filter::NoAbilities
            | Filter::Targets { .. }
            | Filter::InZone(_) => false,
        }
    }
}
