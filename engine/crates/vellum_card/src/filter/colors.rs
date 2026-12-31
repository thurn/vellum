//! Whether a filter reads the colors of the spell it is part of.

use super::Filter;

impl Filter {
    /// Whether this asks whether an object shares a color with the spell it is part of
    /// ([`Filter::SharesColorWithThis`]), itself or through a filter it is made of. The caller
    /// passes the spell's colors as X.
    #[allow(
        clippy::too_many_lines,
        reason = "one exhaustive match, a line per filter"
    )]
    pub const fn reads_this_colors(&self) -> bool {
        match self {
            Filter::SharesColorWithThis => true,
            Filter::Not(filter) => filter.reads_this_colors(),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                let mut i = 0;
                while i < filters.len() {
                    if filters[i].reads_this_colors() {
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
            | Filter::Colored
            | Filter::ColorNotedInDraft(_)
            | Filter::CreatureTypeNotedInDraft(_)
            | Filter::CreatureTypeCountAtLeast(_)
            | Filter::Whose(_)
            | Filter::Owned(_)
            | Filter::OwnedByController
            | Filter::Tapped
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
            | Filter::ManaCostIs(_)
            | Filter::ManaCostHasX
            | Filter::ManaCostHasColor(_)
            | Filter::HasPhyrexianMana
            | Filter::Keywords(_)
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
            | Filter::CrewedByThisThisTurn
            | Filter::BandedWithThis
            | Filter::CrewedOrSaddledThisThisTurn
            | Filter::CrewedThisThisTurn
            | Filter::DealtDamageByThisThisTurn
            | Filter::Targets { .. }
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
            | Filter::InZone(_) => false,
        }
    }
}
