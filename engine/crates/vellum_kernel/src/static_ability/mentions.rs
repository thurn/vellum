//! Which filters ask about a permanent's tapped status, its counters or whether it is attacking,
//! for the layer inputs a static ability reads ([`super::Inputs`]).
//!
//! Implements: none. Classifies filters for the layers' inputs.

use vellum_card::Filter;

use super::attached_to_a;

/// Whether `filter` asks if a permanent is tapped.
#[allow(clippy::too_many_lines, reason = "one arm per filter")]
pub(super) fn mentions_tapped(filter: Filter) -> bool {
    match filter {
        Filter::Tapped => true,
        Filter::Not(filter) | Filter::EquippedWith(filter) => mentions_tapped(*filter),
        Filter::AttachedTo(_) => attached_to_a(filter).is_some_and(mentions_tapped),
        Filter::All(filters) | Filter::AnyOf(filters) => {
            filters.iter().any(|&filter| mentions_tapped(filter))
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
        | Filter::ProtectedBy(_)
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked
        | Filter::EnteredThisTurn
        | Filter::PutIntoGraveyardThisCombat
        | Filter::PutIntoGraveyardThisTurn { .. }
        | Filter::DiscardedByYouThisTurn
        | Filter::DealtDamageThisTurn
        | Filter::DealtNoncombatDamageThisTurn
        | Filter::WasCast
        | Filter::SpellCastOrdinalThisTurn(_)
        | Filter::HasDealtDamage
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::DealtDamageByMatchingThisTurn(_)
        | Filter::ControlledByDealtCombatDamageBy { .. }
        | Filter::BlockedOrBlockedByMatchingThisTurn(_)
        | Filter::DealtCombatDamageToYouThisTurn
        | Filter::DealtDamageToYouThisTurn
        | Filter::EnteredSinceYourLastTurnEnded
        | Filter::EnteredUnderYouThisTurn
        | Filter::AttackedThisCombat
        | Filter::ActivatedThisTurn
        | Filter::BlockedThisTurn
        | Filter::AttackedThisTurn
        | Filter::AttackedOrBlockedSinceYourLastUpkeep
        | Filter::WithCounter(_)
        | Filter::CountersAtLeast(..)
        | Filter::Token
        | Filter::Commander
        | Filter::Named(_)
        | Filter::Stat { .. }
        | Filter::ManaCostIs(_)
        | Filter::ManaCostHasX
        | Filter::HasPhyrexianMana
        | Filter::Keywords(_)
        | Filter::HasWarp
        | Filter::HasForetell
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::Suspended
        | Filter::Renowned
        | Filter::Suspected
        | Filter::Greatest(..)
        | Filter::SameNameAsSpellCastThisTurn
        | Filter::GreatestOfController(..)
        | Filter::LeastOfController(..)
        | Filter::Least(..)
        | Filter::SharesNameWithAnother(_)
        | Filter::SharesCreatureTypeWith(_)
        | Filter::SharesColorWith(_)
        | Filter::SharesLandTypeWith(_)
        | Filter::Unpaired
        | Filter::RingBearer(_)
        | Filter::FaceDown
        | Filter::Transformed
        | Filter::Nameless
        | Filter::Saddled
        | Filter::HasFlashback
        | Filter::HasFreerunning
        | Filter::HasDisguise
        | Filter::HasMorph
        | Filter::HasAwaken
        | Filter::HasMutate
        | Filter::HasDisturb
        | Filter::HasEmbalm
        | Filter::HasEternalize
        | Filter::HasKicker
        | Filter::HasCycling
        | Filter::HasUnearth
        | Filter::HasLevelUp
        | Filter::HasModular
        | Filter::HasAdventure
        | Filter::DoubleFaced
        | Filter::Modal
        | Filter::CastFromOwnersHand
        | Filter::CrewedByThisThisTurn
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::Modified
        | Filter::Equipped
        | Filter::Enchanted { .. }
        | Filter::EnchantedByYou
        | Filter::Multicolored
        | Filter::ColorCount(_)
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::HasManaAbility
        | Filter::CouldProduceColorless
        | Filter::WithToxic
        | Filter::NoAbilities
        | Filter::EnchantedByAnother
        | Filter::SharesCreatureTypeWithThis
        | Filter::SameNameAs(_)
        | Filter::SharesCardTypeWith(_)
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::SharesOneOf(..)
        | Filter::CouldBeTargetedBy(_)
        | Filter::EnchantableByAll(_)
        | Filter::CouldEnchant(_)
        | Filter::AttachedToPlayer(_)
        | Filter::InCombatWith(..)
        | Filter::OneOf(_)
        | Filter::Chosen(_)
        | Filter::ChosenNumberIs(_)
        | Filter::Targets { .. }
        | Filter::InZone(_) => false,
    }
}

/// Whether `filter` asks if a creature is attacking.
#[allow(clippy::too_many_lines, reason = "one arm per filter")]
pub(super) fn mentions_attacking(filter: Filter) -> bool {
    match filter {
        Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingPlayer(_) => true,
        Filter::Not(filter) | Filter::EquippedWith(filter) => mentions_attacking(*filter),
        Filter::AttachedTo(_) => attached_to_a(filter).is_some_and(mentions_attacking),
        Filter::All(filters) | Filter::AnyOf(filters) => {
            filters.iter().any(|&filter| mentions_attacking(filter))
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
        | Filter::ProtectedBy(_)
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked
        | Filter::EnteredThisTurn
        | Filter::PutIntoGraveyardThisCombat
        | Filter::PutIntoGraveyardThisTurn { .. }
        | Filter::DiscardedByYouThisTurn
        | Filter::DealtDamageThisTurn
        | Filter::DealtNoncombatDamageThisTurn
        | Filter::WasCast
        | Filter::SpellCastOrdinalThisTurn(_)
        | Filter::HasDealtDamage
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::DealtDamageByMatchingThisTurn(_)
        | Filter::ControlledByDealtCombatDamageBy { .. }
        | Filter::BlockedOrBlockedByMatchingThisTurn(_)
        | Filter::DealtCombatDamageToYouThisTurn
        | Filter::DealtDamageToYouThisTurn
        | Filter::EnteredSinceYourLastTurnEnded
        | Filter::EnteredUnderYouThisTurn
        | Filter::AttackedThisCombat
        | Filter::ActivatedThisTurn
        | Filter::BlockedThisTurn
        | Filter::AttackedThisTurn
        | Filter::AttackedOrBlockedSinceYourLastUpkeep
        | Filter::WithCounter(_)
        | Filter::CountersAtLeast(..)
        | Filter::Token
        | Filter::Commander
        | Filter::Named(_)
        | Filter::Stat { .. }
        | Filter::ManaCostIs(_)
        | Filter::Keywords(_)
        | Filter::HasWarp
        | Filter::HasForetell
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::Suspended
        | Filter::Renowned
        | Filter::Suspected
        | Filter::Greatest(..)
        | Filter::SameNameAsSpellCastThisTurn
        | Filter::GreatestOfController(..)
        | Filter::LeastOfController(..)
        | Filter::Least(..)
        | Filter::SharesNameWithAnother(_)
        | Filter::SharesCreatureTypeWith(_)
        | Filter::SharesColorWith(_)
        | Filter::SharesLandTypeWith(_)
        | Filter::Unpaired
        | Filter::RingBearer(_)
        | Filter::FaceDown
        | Filter::Transformed
        | Filter::Nameless
        | Filter::Saddled
        | Filter::HasFlashback
        | Filter::HasFreerunning
        | Filter::HasDisguise
        | Filter::HasMorph
        | Filter::HasAwaken
        | Filter::HasMutate
        | Filter::HasDisturb
        | Filter::HasEmbalm
        | Filter::HasEternalize
        | Filter::HasKicker
        | Filter::HasCycling
        | Filter::HasUnearth
        | Filter::HasLevelUp
        | Filter::HasModular
        | Filter::HasAdventure
        | Filter::DoubleFaced
        | Filter::Modal
        | Filter::CastFromOwnersHand
        | Filter::CrewedByThisThisTurn
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::Modified
        | Filter::Equipped
        | Filter::Enchanted { .. }
        | Filter::EnchantedByYou
        | Filter::Multicolored
        | Filter::ColorCount(_)
        | Filter::EnchantedByAnother
        | Filter::SharesCreatureTypeWithThis
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::HasManaAbility
        | Filter::CouldProduceColorless
        | Filter::WithToxic
        | Filter::NoAbilities
        | Filter::SameNameAs(_)
        | Filter::SharesCardTypeWith(_)
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::SharesOneOf(..)
        | Filter::CouldBeTargetedBy(_)
        | Filter::EnchantableByAll(_)
        | Filter::CouldEnchant(_)
        | Filter::AttachedToPlayer(_)
        | Filter::InCombatWith(..)
        | Filter::OneOf(_)
        | Filter::Chosen(_)
        | Filter::ChosenNumberIs(_)
        | Filter::Targets { .. }
        | Filter::InZone(_)
        | Filter::ManaCostHasX
        | Filter::HasPhyrexianMana => false,
    }
}

/// Whether `filter` asks which creatures are in a block with one, which are blocking, or which
/// attackers are unblocked.
pub(super) fn mentions_block(filter: Filter) -> bool {
    let mut found = false;
    filter.walk(&mut |node| {
        found |= matches!(
            node,
            vellum_card::Node::Filter(
                Filter::InCombatWith(..) | Filter::Unblocked | Filter::Blocking
            )
        );
    });
    found
}

/// Whether `filter` asks if a permanent entered this turn.
pub(super) fn mentions_entered(filter: Filter) -> bool {
    let mut found = false;
    filter.walk(&mut |node| {
        found |= matches!(node, vellum_card::Node::Filter(Filter::EnteredThisTurn));
    });
    found
}

/// Whether `filter` asks if a permanent, or a suspended card, has a counter of some kind.
#[allow(clippy::too_many_lines, reason = "one arm per filter")]
pub(super) fn mentions_counter(filter: Filter) -> bool {
    match filter {
        Filter::WithCounter(_)
        | Filter::CountersAtLeast(..)
        | Filter::Modified
        | Filter::Suspended => true,
        Filter::Not(filter) | Filter::EquippedWith(filter) => mentions_counter(*filter),
        Filter::AttachedTo(_) => attached_to_a(filter).is_some_and(mentions_counter),
        Filter::All(filters) | Filter::AnyOf(filters) => {
            filters.iter().any(|&filter| mentions_counter(filter))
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
        | Filter::ProtectedBy(_)
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked
        | Filter::EnteredThisTurn
        | Filter::PutIntoGraveyardThisCombat
        | Filter::PutIntoGraveyardThisTurn { .. }
        | Filter::DiscardedByYouThisTurn
        | Filter::DealtDamageThisTurn
        | Filter::DealtNoncombatDamageThisTurn
        | Filter::WasCast
        | Filter::SpellCastOrdinalThisTurn(_)
        | Filter::HasDealtDamage
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::DealtDamageByMatchingThisTurn(_)
        | Filter::ControlledByDealtCombatDamageBy { .. }
        | Filter::BlockedOrBlockedByMatchingThisTurn(_)
        | Filter::DealtCombatDamageToYouThisTurn
        | Filter::DealtDamageToYouThisTurn
        | Filter::EnteredSinceYourLastTurnEnded
        | Filter::EnteredUnderYouThisTurn
        | Filter::AttackedThisCombat
        | Filter::ActivatedThisTurn
        | Filter::BlockedThisTurn
        | Filter::AttackedThisTurn
        | Filter::AttackedOrBlockedSinceYourLastUpkeep
        | Filter::Token
        | Filter::Commander
        | Filter::Named(_)
        | Filter::Stat { .. }
        | Filter::ManaCostIs(_)
        | Filter::ManaCostHasX
        | Filter::HasPhyrexianMana
        | Filter::Keywords(_)
        | Filter::HasWarp
        | Filter::HasForetell
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::Renowned
        | Filter::Suspected
        | Filter::Greatest(..)
        | Filter::SameNameAsSpellCastThisTurn
        | Filter::GreatestOfController(..)
        | Filter::LeastOfController(..)
        | Filter::Least(..)
        | Filter::SharesNameWithAnother(_)
        | Filter::SharesCreatureTypeWith(_)
        | Filter::SharesColorWith(_)
        | Filter::SharesLandTypeWith(_)
        | Filter::Unpaired
        | Filter::RingBearer(_)
        | Filter::FaceDown
        | Filter::Transformed
        | Filter::Nameless
        | Filter::Saddled
        | Filter::CrewedByThisThisTurn
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::Equipped
        | Filter::Enchanted { .. }
        | Filter::EnchantedByYou
        | Filter::Multicolored
        | Filter::ColorCount(_)
        | Filter::EnchantedByAnother
        | Filter::SharesCreatureTypeWithThis
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::HasManaAbility
        | Filter::CouldProduceColorless
        | Filter::WithToxic
        | Filter::NoAbilities
        | Filter::SameNameAs(_)
        | Filter::SharesCardTypeWith(_)
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::SharesOneOf(..)
        | Filter::CouldBeTargetedBy(_)
        | Filter::EnchantableByAll(_)
        | Filter::CouldEnchant(_)
        | Filter::AttachedToPlayer(_)
        | Filter::InCombatWith(..)
        | Filter::OneOf(_)
        | Filter::Chosen(_)
        | Filter::ChosenNumberIs(_)
        | Filter::Targets { .. }
        | Filter::HasFlashback
        | Filter::HasFreerunning
        | Filter::HasDisguise
        | Filter::HasMorph
        | Filter::HasAwaken
        | Filter::HasMutate
        | Filter::HasDisturb
        | Filter::HasEmbalm
        | Filter::HasEternalize
        | Filter::HasKicker
        | Filter::HasCycling
        | Filter::HasUnearth
        | Filter::HasLevelUp
        | Filter::HasModular
        | Filter::HasAdventure
        | Filter::DoubleFaced
        | Filter::Modal
        | Filter::CastFromOwnersHand
        | Filter::InZone(_) => false,
    }
}
