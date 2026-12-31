//! The queries that ask whose names, target player or controller a [`Filter`] reads.

use super::super::Filter;
use crate::ChosenKind;
use crate::effect::Players;

impl Filter {
    /// Whether this is "other" than what the ability triggered on, as in "whenever a creature
    /// attacks, ... each other attacking creature".
    pub const fn is_other_than_triggered_on(&self) -> bool {
        matches!(
            self,
            Filter::Not(Filter::OneOf(crate::Objects::TriggeredOn))
        )
    }

    /// Whether this names other objects of the resolution ([`Filter::SameNameAs`],
    /// [`Filter::OneOf`], [`Filter::AttachedTo`]) or a player that the resolution finds
    /// ([`Filter::AttackingPlayer`] of "that player"), or compares names with a
    /// chosen name ([`Filter::Chosen`] of [`ChosenKind::CardName`]), itself or through a filter
    /// it is made of.
    pub const fn compares_names(&self) -> bool {
        match self {
            Filter::SameNameAs(_)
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
            | Filter::OneOf(_)
            | Filter::CreatedWithThis
            | Filter::AttachedTo(_)
            | Filter::AttachedToPlayer(_)
            | Filter::InCombatWith(..)
            | Filter::AttackingSameAs(_)
            | Filter::AttackingPlayer(
                crate::Players::ThatPlayer
                | crate::Players::DefendingPlayer
                | crate::Players::MostLife
                | crate::Players::NotedInDraft(_),
            )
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
            | Filter::ChosenNumberIs(_)
            | Filter::Any
            | Filter::Types(_)
            | Filter::Supertypes(_)
            | Filter::Historic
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
            | Filter::Named(_)
            | Filter::NameNotedInDraft(_)
            | Filter::NameFirstPrintedIn(_)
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
            | Filter::InZone(_) => false,
        }
    }

    /// Whether it asks for what a targeted player ([`Players::Target`]) or "that player"
    /// ([`Players::ThatPlayer`]) owns, or what an object's controller ([`Players::ControllerOf`])
    /// controls, which a resolution finds.
    pub fn reads_target_player(&self) -> bool {
        if let Filter::All(filters) | Filter::AnyOf(filters) = self {
            return filters.iter().any(Filter::reads_target_player);
        }
        if let Filter::Not(filter) = self {
            return filter.reads_target_player();
        }
        matches!(
            self,
            Filter::Owned(Players::Target(_) | Players::ThatPlayer)
                | Filter::Whose(Players::ControllerOf(_))
        )
    }

    /// Whether it asks for permanents controlled by an object's controller
    /// ([`Players::ControllerOf`]), which only a resolving instruction's set reads.
    pub const fn reads_controller_of_object(&self) -> bool {
        if let Filter::All(filters) | Filter::AnyOf(filters) = self {
            let mut i = 0;
            while i < filters.len() {
                if filters[i].reads_controller_of_object() {
                    return true;
                }
                i += 1;
            }
            return false;
        }
        if let Filter::Not(filter) = self {
            return filter.reads_controller_of_object();
        }
        matches!(self, Filter::Whose(Players::ControllerOf(_)))
    }

    /// Whether it refuses the permanent its ability's cost tapped, "other than the creature tapped
    /// this way": `Not(&OneOf(&Objects::Paid(CostAction::Tap)))`. A target spec reads it of the
    /// ability on the stack; no filter evaluation knows what that cost took. Targets are chosen
    /// before the cost is paid (see CR 601.2h), when it refuses what the source is attached to,
    /// so it is for a cost that taps the enchanted creature.
    pub const fn excludes_tapped_as_cost(&self) -> bool {
        if let Filter::All(filters) = self {
            let mut i = 0;
            while i < filters.len() {
                if filters[i].excludes_tapped_as_cost() {
                    return true;
                }
                i += 1;
            }
        }
        matches!(
            self,
            Filter::Not(Filter::OneOf(crate::Objects::Paid(crate::CostAction::Tap)))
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
}
