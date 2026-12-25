//! What a filter of spells reads of how a spell is cast.

use super::Filter;
use crate::ids::ZoneSet;

impl Filter {
    /// The zones a spell is cast from one of, as "spells you cast from your graveyard" and
    /// "spells you cast from your graveyard or from exile" ask, themselves or in a conjunction:
    /// [`Filter::InZone`], or [`Filter::AnyOf`] several, in the `spells` of a
    /// [`crate::Governed::SpellCosts`]. A graveyard, hand or library is the caster's own, and exile
    /// is anyone's. Empty for a filter that asks for no zone.
    pub const fn cast_zones(&self) -> ZoneSet {
        if let Filter::InZone(zone) = self {
            return ZoneSet::of(*zone);
        }
        if let Filter::All(filters) = self {
            let mut i = 0;
            while i < filters.len() {
                let zones = filters[i].cast_zones();
                if !zones.is_empty() {
                    return zones;
                }
                i += 1;
            }
        }
        let mut zones = ZoneSet::NONE;
        if let Filter::AnyOf(filters) = self {
            let mut i = 0;
            while i < filters.len() {
                let Filter::InZone(zone) = filters[i] else {
                    return ZoneSet::NONE;
                };
                zones = zones.union(ZoneSet::of(zone));
                i += 1;
            }
        }
        zones
    }

    /// Whether every spell this accepts has a target: it is [`Filter::Targets`], or a conjunction
    /// with one.
    pub const fn needs_a_target(&self) -> bool {
        if let Filter::All(filters) = self {
            let mut i = 0;
            while i < filters.len() {
                if filters[i].needs_a_target() {
                    return true;
                }
                i += 1;
            }
        }
        matches!(self, Filter::Targets { .. })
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
            | Filter::Historic
            | Filter::SubtypeWord(_)
            | Filter::ColorWords(_)
            | Filter::Colorless
            | Filter::SharesColorWithThis
            | Filter::SharesCreatureTypeWithThis
            | Filter::NoAbilities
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
            | Filter::OneOf(_)
            | Filter::Chosen(_)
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
            | Filter::Modal
            | Filter::CrewedByThisThisTurn
            | Filter::CrewedOrSaddledThisThisTurn
            | Filter::DealtDamageByThisThisTurn
            | Filter::Modified
            | Filter::Equipped
            | Filter::Enchanted { .. }
            | Filter::EnchantedByYou
            | Filter::Multicolored
            | Filter::InZone(_) => false,
        }
    }
}
