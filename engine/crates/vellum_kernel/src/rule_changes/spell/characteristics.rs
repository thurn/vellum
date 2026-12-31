//! Which filters ask only for what a spell is by its own characteristics.
//!
//! Implements: none. Validates the spell filters used by rule changes.

use vellum_card::{Comparison, Filter, Stat, StatValue};

/// Which comparisons of a spell's mana value a rule change may make. The mana value of a spell
/// with {X} rises with X, so a rule that a larger X could start to apply to needs its reader
/// to try every X.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ManaValues {
    None,
    /// "With mana value N or less", which only the least X can meet.
    AtMost,
    /// Any comparison with a number, for a cost change whose reader tries each X that could start
    /// or end it: past the number, no larger X changes the answer, as one that is prime could.
    Bounded,
    /// Any comparison, for a permission whose reader finds the least X it accepts.
    Any,
}

#[allow(clippy::too_many_lines, reason = "one arm per filter")]
pub(super) fn of_spell_characteristics(filter: Filter, values: ManaValues) -> bool {
    match filter {
        Filter::Any
        | Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::Historic
        | Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::Colored
        | Filter::ColorNotedInDraft(_)
        | Filter::CreatureTypeNotedInDraft(_)
        | Filter::CreatureTypeCountAtLeast(_)
        | Filter::Multicolored
        | Filter::ColorCount(_)
        | Filter::NameFirstPrintedIn(_)
        | Filter::Named(_)
        | Filter::Keywords(_)
        | Filter::FaceDown
        | Filter::HasAdventure
        | Filter::EnchantsCreature
        | Filter::HasFreerunning
        | Filter::HasForetell
        | Filter::HasAwaken
        | Filter::HasMutate
        | Filter::HasCascade
        | Filter::HasCycling
        | Filter::ManaCostIs(_)
        | Filter::ManaCostHasX
        | Filter::ManaCostHasColor(_)
        | Filter::HasPhyrexianMana => true,
        Filter::Stat {
            stat: Stat::ManaValue,
            cmp,
            value: StatValue::Number(_),
        } => match values {
            ManaValues::None => false,
            ManaValues::AtMost => cmp == Comparison::AtMost,
            ManaValues::Bounded => cmp != Comparison::Prime,
            ManaValues::Any => true,
        },
        // No bound says which mana values are odd or even, as none says which are prime.
        Filter::Stat {
            stat: Stat::ManaValue,
            value: StatValue::Odd | StatValue::Even,
            ..
        } => values == ManaValues::Any,
        // A face doesn't say whether its card has another.
        Filter::DoubleFaced
        | Filter::Transformed
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::OwnedByController
        | Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingPlayerOrPlaneswalkers(_)
        | Filter::AttackingAlone
        | Filter::AttackingAnotherPlayerThan(_)
        | Filter::AttackingPlayer(_)
        | Filter::ProtectedBy(_)
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked
        | Filter::EnteredThisTurn
        | Filter::CameUnderControlThisTurn
        | Filter::PutIntoGraveyardThisCombat
        | Filter::PutIntoGraveyardThisTurn { .. }
        | Filter::DiscardedByYouThisTurn
        | Filter::ExiledWithCardsNamed(_)
        | Filter::GraveArrival(_)
        | Filter::DealtDamageThisTurn
        | Filter::DealtNoncombatDamageThisTurn
        | Filter::WasCast
        | Filter::CastThisTurnByYou
        | Filter::RepresentedByCard
        | Filter::PaidWithManaFrom(_)
        | Filter::SpellCastOrdinalThisTurn(_)
        | Filter::HasDealtDamage
        | Filter::HasDealtCombatDamage
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::DealtDamageByMatchingThisTurn(_)
        | Filter::ControlledByDealtCombatDamageBy { .. }
        | Filter::BlockedOrBlockedByMatchingThisTurn(_)
        | Filter::DealtCombatDamageToYouThisTurn
        | Filter::AttackedYouThisTurn
        | Filter::DealtDamageToYouThisTurn
        | Filter::EnteredSinceYourLastTurnEnded
        | Filter::EnteredUnderYouThisTurn
        | Filter::PutPlusOneCounterOnThisTurn
        | Filter::PutCounterOnThisTurn
        | Filter::AttackedThisCombat
        | Filter::EnlistedThisCombat
        | Filter::TurnedUpThisTurn
        | Filter::Past(_)
        | Filter::ActivatedThisTurn
        | Filter::CouldHaveAttackedThisTurn
        | Filter::BlockedThisTurn
        | Filter::AttackedThisTurn
        | Filter::AttackedOrBlockedSinceYourLastUpkeep
        | Filter::WithCounter(_)
        | Filter::CountersAtLeast(..)
        | Filter::Tapped
        | Filter::Token
        | Filter::Nameless
        | Filter::Commander
        | Filter::Stat { .. }
        | Filter::HasWarp
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::Suspended
        | Filter::Goaded
        | Filter::Renowned
        | Filter::Stickered(_)
        | Filter::Suspected
        | Filter::Prepared
        | Filter::Greatest(..)
        | Filter::SameNameAsSpellCastThisTurn
        | Filter::GreatestOfController(..)
        | Filter::GreatestAmong(..)
        | Filter::ControllerControls(_)
        | Filter::ControllerHasAtMost(..)
        | Filter::LeastOfController(..)
        | Filter::Least(..)
        | Filter::SharesNameWithAnother(_)
        | Filter::SharesCreatureTypeWith(_)
        | Filter::SharesColorWith(_)
        | Filter::SharesColorWithLibraryTop
        | Filter::SharesMostCommonColor
        | Filter::SharesColorWithLastSpellCast
        | Filter::SharesColorWithActivationMana
        | Filter::SharesLandTypeWith(_)
        | Filter::Unpaired
        | Filter::RingBearer(_)
        | Filter::Saddled
        | Filter::HasFlashback
        | Filter::HasDisguise
        | Filter::HasMadness
        | Filter::HasMorph
        | Filter::HasProtection
        | Filter::HasPartner
        | Filter::HasDisturb
        | Filter::HasEmbalm
        | Filter::HasEternalize
        | Filter::HasKicker
        | Filter::HasUnearth
        | Filter::HasLevelUp
        | Filter::HasModular
        | Filter::HasFading
        | Filter::HasCumulativeUpkeep
        | Filter::HasSuspend
        | Filter::CommanderKeyword(_)
        | Filter::Modal
        | Filter::CastFrom(_)
        | Filter::CrewedByThisThisTurn
        | Filter::BandedWithThis
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::CrewedThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::Modified
        | Filter::Equipped
        | Filter::EquippedWith(_)
        | Filter::Enchanted { .. }
        | Filter::EnchantedByYou
        | Filter::EnchantedByAnother
        | Filter::SharesCreatureTypeWithThis
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::HasTapAbility
        | Filter::HasRampage
        | Filter::HasManaAbility
        | Filter::CouldProduceColorless
        | Filter::WithToxic
        | Filter::NoAbilities
        | Filter::NameNotedInDraft(_)
        | Filter::SameNameAs(_)
        | Filter::SameNameAsSplicedOnto(_)
        | Filter::SharesCardTypeWith(_)
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::SharesColorWithObjects(_)
        | Filter::SharesOneOf(..)
        | Filter::CouldBeTargetedBy(_)
        | Filter::LastCardDrawnThisTurn
        | Filter::TargetedByAbilityOf(_)
        | Filter::EnchantableByAll(_)
        | Filter::CouldEnchant(_)
        | Filter::AttachedTo(_)
        | Filter::AttachedToPlayer(_)
        | Filter::InCombatWith(..)
        | Filter::AttackingSameAs(_)
        | Filter::OneOf(_)
        | Filter::CreatedWithThis
        | Filter::Chosen(_)
        | Filter::ChosenNumberIs(_)
        | Filter::Targets { .. }
        | Filter::SharesColorWithThis
        | Filter::InZone(_) => false,
        Filter::Not(filter) => of_spell_characteristics(*filter, values),
        Filter::All(filters) | Filter::AnyOf(filters) => filters
            .iter()
            .all(|&filter| of_spell_characteristics(filter, values)),
    }
}
