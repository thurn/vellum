//! Which filters compare an object with a chosen value that is no characteristic.

use super::Filter;
use crate::ChosenKind;

impl Filter {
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
            | Filter::DealtDamageByMatchingThisTurn(_)
            | Filter::BlockedOrBlockedByMatchingThisTurn(_)
            | Filter::DealtCombatDamageToYouThisTurn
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
