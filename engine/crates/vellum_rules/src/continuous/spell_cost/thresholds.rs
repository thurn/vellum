//! Mana value thresholds where casting with a different X makes a cost drop.
//!
//! Implements: none. Finds where an existing spell-cost rule changes applicability.

use vellum_card::{Comparison, Face, Filter, SpellCost, Stat, StatValue, Words};

use super::accepts_through;

/// Whether a spell that `change` applied to if `before`, and applies to if `after`, now costs less.
const fn is_drop(change: SpellCost, before: bool, after: bool) -> bool {
    match change {
        SpellCost::Less(_)
        | SpellCost::LessForKind(..)
        | SpellCost::LessForBuyback(_)
        | SpellCost::LessBy(_)
        | SpellCost::LessByForKind(..)
        | SpellCost::LessByItsOwn(_)
        | SpellCost::NextLessBy(_)
        | SpellCost::NextUndaunted
        | SpellCost::NextAffinity(_)
        | SpellCost::LessMana(_)
        | SpellCost::LessColoredMana(_)
        | SpellCost::LessManaForEach(_)
        | SpellCost::LessPerTarget(_)
        | SpellCost::LessPerCreatureTarget(_)
        | SpellCost::LessIfTargetController { .. }
        | SpellCost::LessPerSameNameInGraveyard { .. }
        | SpellCost::LessPerChosenColor
        | SpellCost::LessPerSharedCardType(_) => !before && after,
        SpellCost::More(_)
        | SpellCost::MoreColoredMana(_)
        | SpellCost::MoreForKind(..)
        | SpellCost::MoreOffTurn(_)
        | SpellCost::MoreBy(_)
        | SpellCost::AtLeast(_)
        | SpellCost::PerExtraTarget(_)
        | SpellCost::PartPerSymbol(..)
        | SpellCost::Life(_)
        | SpellCost::LifePerTarget(_)
        | SpellCost::MorePerTarget(_) => before && !after,
    }
}

/// A composed mana-value predicate can change only at one of its leaf thresholds.
#[allow(clippy::too_many_lines, reason = "one arm per filter")]
pub(super) fn last_drop_in_filter(
    filter: Filter,
    whole: Filter,
    face: &Face,
    change: SpellCost,
    words: &Words,
) -> Option<u64> {
    match filter {
        Filter::Stat {
            stat: Stat::ManaValue,
            cmp,
            value: StatValue::Number(n),
        } => {
            let least = face.cost.mana_value_with_x(0);
            // The mana values at which the comparison starts or stops holding.
            let n = u64::try_from(n).ok()?;
            let changes: &[u64] = match cmp {
                Comparison::AtLeast | Comparison::LessThan => &[n],
                Comparison::AtMost | Comparison::MoreThan => &[n + 1],
                Comparison::Equal => &[n, n + 1],
                Comparison::Prime => {
                    unreachable!("the card table refuses a cost change for a prime mana value")
                }
            };
            let drops = |x: &u64| {
                let accepted = |x| accepts_through(whole, face, None, x, words);
                is_drop(change, accepted(x - 1), accepted(*x))
            };
            (changes.iter())
                .filter_map(|value| value.checked_sub(least).filter(|&more| more > 0))
                .map(|more| more.div_ceil(u64::from(face.cost.x)))
                .filter(drops)
                .max()
        }
        Filter::Not(inner) => last_drop_in_filter(*inner, whole, face, change, words),
        Filter::All(filters) | Filter::AnyOf(filters) => filters
            .iter()
            .filter_map(|&inner| last_drop_in_filter(inner, whole, face, change, words))
            .max(),
        Filter::Any
        | Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::Historic
        | Filter::Keywords(_)
        | Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::SharesColorWithThis
        | Filter::Colored
        | Filter::ColorNotedInDraft(_)
        | Filter::CreatureTypeNotedInDraft(_)
        | Filter::CreatureTypeCountAtLeast(_)
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::OwnedByController
        | Filter::Tapped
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
        | Filter::Token
        | Filter::Commander
        | Filter::NameFirstPrintedIn(_)
        | Filter::Named(_)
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
        | Filter::Stat { .. }
        | Filter::HasWarp
        | Filter::HasForetell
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
        | Filter::FaceDown
        | Filter::Transformed
        | Filter::Nameless
        | Filter::Saddled
        | Filter::HasFlashback
        | Filter::HasFreerunning
        | Filter::HasDisguise
        | Filter::HasMadness
        | Filter::HasMorph
        | Filter::HasProtection
        | Filter::HasPartner
        | Filter::HasAwaken
        | Filter::HasMutate
        | Filter::HasCascade
        | Filter::HasDisturb
        | Filter::HasEmbalm
        | Filter::HasEternalize
        | Filter::HasKicker
        | Filter::HasCycling
        | Filter::HasUnearth
        | Filter::HasLevelUp
        | Filter::HasModular
        | Filter::HasFading
        | Filter::HasCumulativeUpkeep
        | Filter::HasSuspend
        | Filter::CommanderKeyword(_)
        | Filter::HasAdventure
        | Filter::EnchantsCreature
        | Filter::DoubleFaced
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
        | Filter::Multicolored
        | Filter::ColorCount(_)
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
        | Filter::Targets { .. }
        | Filter::ManaCostIs(_)
        | Filter::ManaCostHasX
        | Filter::ManaCostHasColor(_)
        | Filter::HasPhyrexianMana
        | Filter::InZone(_)
        | Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingPlayerOrPlaneswalkers(_)
        | Filter::AttackingAlone
        | Filter::AttackingAnotherPlayerThan(_)
        | Filter::AttackingPlayer(_)
        | Filter::ProtectedBy(_)
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked => None,
    }
}
