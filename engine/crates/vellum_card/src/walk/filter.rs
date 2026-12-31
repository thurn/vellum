//! Walking a [`Filter`].

use super::{Node, Visit};
use crate::effect::Objects;
use crate::effect::Players;
use crate::filter::Filter;

impl Filter {
    /// Calls `visit` with this filter and then with every part inside it.
    #[allow(clippy::too_many_lines, reason = "one arm per filter")]
    pub fn walk(&self, visit: Visit) {
        visit(Node::Filter(self));
        match self {
            Filter::Any
            | Filter::Chosen(_)
            | Filter::ChosenNumberIs(_)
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
            | Filter::Attacking
            | Filter::AttackingYouOrYourPlaneswalkers
            | Filter::AttackingAlone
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
            | Filter::LastCardDrawnThisTurn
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
            | Filter::OwnedByController
            | Filter::Tapped
            | Filter::Token
            | Filter::Commander
            | Filter::NameFirstPrintedIn(_)
            | Filter::Named(_)
            | Filter::NameNotedInDraft(_)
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
            | Filter::LeastOfController(..)
            | Filter::Least(..)
            | Filter::Unpaired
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
            | Filter::CreatedWithThis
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
            | Filter::SharesColorWithLibraryTop
            | Filter::SharesMostCommonColor
            | Filter::SharesColorWithLastSpellCast
            | Filter::SharesColorWithActivationMana
            | Filter::HasManaAbility
            | Filter::CouldProduceColorless
            | Filter::WithToxic
            | Filter::NoAbilities
            | Filter::InZone(_) => {}
            Filter::Whose(players)
            | Filter::Owned(players)
            | Filter::RingBearer(players)
            | Filter::AttackingPlayer(players)
            | Filter::AttackingPlayerOrPlaneswalkers(players)
            | Filter::ProtectedBy(players)
            | Filter::GreatestAmong(_, _, players)
            | Filter::AttachedToPlayer(players) => {
                players.walk(visit);
            }
            Filter::Stat { value, .. } => {
                if let crate::StatValue::Amount(amount) = value {
                    amount.walk(visit);
                }
            }
            Filter::SameNameAs(objects)
            | Filter::SameNameAsSplicedOnto(objects)
            | Filter::SharesCardTypeWith(objects)
            | Filter::SharesCreatureTypeWithObjects(objects)
            | Filter::SharesColorWithObjects(objects)
            | Filter::SharesOneOf(_, objects)
            | Filter::CouldBeTargetedBy(objects)
            | Filter::EnchantableByAll(objects)
            | Filter::CouldEnchant(objects)
            | Filter::OneOf(objects)
            | Filter::AttachedTo(objects)
            | Filter::InCombatWith(_, objects)
            | Filter::AttackingSameAs(objects)
            | Filter::AttackingAnotherPlayerThan(objects) => {
                objects.walk(visit);
            }
            Filter::Targets { what, .. } => match what {
                crate::Recipients::Players(players) => players.walk(visit),
                crate::Recipients::Permanents(objects) | crate::Recipients::AttackedBy(objects) => {
                    objects.walk(visit);
                }
                crate::Recipients::Both(players, objects) => {
                    players.walk(visit);
                    objects.walk(visit);
                }
                crate::Recipients::PlayersWho(players, condition) => {
                    players.walk(visit);
                    condition.walk(visit);
                }
                crate::Recipients::TargetAndCreatures(spec) => {
                    Players::Target(*spec).walk(visit);
                    Objects::Target(*spec).walk(visit);
                }
                crate::Recipients::RandomOpponent => {}
            },
            Filter::Not(filter)
            | Filter::TargetedByAbilityOf(filter)
            | Filter::SharesNameWithAnother(filter)
            | Filter::SharesCreatureTypeWith(filter)
            | Filter::SharesColorWith(filter)
            | Filter::SharesLandTypeWith(filter)
            | Filter::EquippedWith(filter)
            | Filter::ControllerControls(filter)
            | Filter::ControllerHasAtMost(_, filter)
            | Filter::DealtDamageByMatchingThisTurn(filter)
            | Filter::BlockedOrBlockedByMatchingThisTurn(filter)
            | Filter::ControlledByDealtCombatDamageBy {
                sources: filter, ..
            } => filter.walk(visit),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                for filter in *filters {
                    filter.walk(visit);
                }
            }
        }
    }
}
