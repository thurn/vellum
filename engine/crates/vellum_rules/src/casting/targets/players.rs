//! Which players a target spec may choose.
//!
//! Implements: none. Applies the parent module's rules to players.

use std::cmp::Ordering;

use crate::card::{Players, TargetKind, TargetSpec};
use crate::continuous::layers::controlling_more;
use crate::filter::{self, Filter};
use crate::ids::Seat;
use vellum_card::{Amount, CarriedChoice, Condition, Objects, PlayerDamage, Span};
use vellum_kernel::Number as _;
use vellum_kernel::trackers::Count;

/// Whether a target spec can choose `player`: "target player" and "target opponent" ask the
/// filter, and "any target" may choose every player, since its filter is for permanents.
/// `carried` is the player a triggered ability carries, whom "target players other than that
/// player" leaves out. With no such player that spec chooses nobody.
#[allow(clippy::too_many_lines, reason = "one arm per filter")]
pub(crate) fn player_matches<L: crate::layout::Layout>(
    s: &crate::state::State<L>,
    t: &crate::table::GameTable,
    source: Option<crate::state::ObjectRef<L>>,
    spec: &TargetSpec,
    player: Seat,
    you: Seat,
    carried: Option<Seat>,
) -> bool {
    // "Their opponent", of the player who chooses, not of the ability's controller. See CR
    // 608.2b: counted again as the ability resolves.
    if let Some(CarriedChoice::OpponentsControllingMore(types)) = spec.chosen_by_carried {
        return carried.is_some_and(|that| controlling_more(s, that, types).contains(player));
    }
    if let Some(CarriedChoice::OpponentsWithMore(&amount)) = spec.chosen_by_carried {
        return source.zip(carried).is_some_and(|(source, that)| {
            compares(s, t, source.slot, that, player, amount, Ordering::Greater)
        });
    }
    if let Some(CarriedChoice::OpponentsWithFewer(&amount)) = spec.chosen_by_carried {
        return source.zip(carried).is_some_and(|(source, that)| {
            compares(s, t, source.slot, that, player, amount, Ordering::Less)
        });
    }
    match spec.kind {
        TargetKind::Player => match spec.filter {
            Filter::Any => true,
            // "Target player other than this artifact's owner": the owner, not the controller.
            // A token or card has the same owner once it has left (see CR 608.2h).
            Filter::Whose(Players::EachOther(Players::OwnerOf(Objects::This))) => {
                source.is_some_and(|source| s.object(source.slot).owner() != Some(player))
            }
            Filter::Whose(Players::EachOther(Players::ThatPlayer)) => {
                carried.is_some_and(|that| that != player)
            }
            // See CR 608.2b. Check the original source again even if paying the cost
            // moved it to another zone (see CR 608.2h).
            Filter::Whose(Players::DealtCombatDamageByThisThisTurn) => {
                source.is_some_and(|source| s.combat_damaged_by(source).contains(player))
            }
            // See CR 608.2b: asked again as the ability resolves.
            Filter::Whose(Players::LostLifeThisTurn) => !s
                .counted(t, Count::LifeLost, Span::ThisTurn, player)
                .is_zero(),
            Filter::Whose(Players::AttackedThisTurn) => !s
                .counted(t, Count::AttackersDeclared, Span::ThisTurn, player)
                .is_zero(),
            Filter::Whose(_) if spec.filter == Filter::ACTIVE_OPPONENT => {
                player == s.turn().active() && filter::is_for(&Players::EachOpponent, player, you)
            }
            // See CR 608.2b, "it checks whether the targets are still legal." Use the original
            // source's damage history even if it left before resolution (see CR 608.2h).
            Filter::Whose(Players::Who(among, Condition::DamageHistory(PlayerDamage::ByThis))) => {
                filter::is_for(among, player, you)
                    && source.is_some_and(|source| s.damaged_this_game_by(source).contains(player))
            }
            Filter::Whose(players) => filter::is_for(players, player, you),
            // In combat or not, and once the source has left too (see CR 608.2h).
            Filter::DealtDamageByThisThisTurn => {
                source.is_some_and(|source| !s.damage_dealt_to(source, player).is_zero())
            }
            Filter::Types(_)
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
            | Filter::Commander
            | Filter::NameFirstPrintedIn(_)
            | Filter::Named(_)
            | Filter::NameNotedInDraft(_)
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
            | Filter::Targets { .. }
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
            | Filter::Not(_)
            | Filter::All(_)
            | Filter::AnyOf(_)
            | Filter::InZone(_) => unreachable!("a player filter is Any or Whose"),
        },
        TargetKind::PermanentOrPlayer => true,
        // "Permanent or opponent": the filter is for the permanents here too.
        TargetKind::PermanentOrOpponent => filter::is_for(&Players::EachOpponent, player, you),
        // See CR 608.2b: asked again as the spell resolves.
        TargetKind::DamagedPermanentOrPlayer => {
            s.turn_flagged(crate::state::TurnFlag::DealtDamage, player)
        }
        TargetKind::Permanent
        | TargetKind::Spell
        | TargetKind::SpellOrPermanent
        | TargetKind::GraveyardCard
        | TargetKind::ExiledCard
        | TargetKind::AnteCard
        | TargetKind::GraveyardOrExiledCard
        | TargetKind::PermanentOrGraveyardCard
        | TargetKind::PermanentOrExiledCard
        | TargetKind::SpellPermanentOrGraveyardCard
        | TargetKind::Ability
        | TargetKind::ActivatedAbility
        | TargetKind::LoyaltyAbility
        | TargetKind::TriggeredAbility
        | TargetKind::SpellOrTriggeredAbility
        | TargetKind::SpellOrAbility => false,
    }
}

/// Whether `player` is an opponent of `that` for whom `amount` stands to theirs as `wanted` says:
/// "target player who has more cards in hand than they do and is their opponent", or whose
/// graveyard has fewer creature cards (see CR 115.1).
#[cold]
#[inline(never)]
fn compares<L: crate::layout::Layout>(
    s: &crate::state::State<L>,
    t: &crate::table::GameTable,
    slot: L::Slot,
    that: Seat,
    player: Seat,
    amount: Amount,
    wanted: Ordering,
) -> bool {
    // A table too small to count offers nobody.
    let count = |of| crate::interpret::amount_for(s, t, slot, of, amount).ok();
    s.opponents_of(that).contains(player)
        && matches!((count(player), count(that)), (Some(theirs), Some(own)) if theirs.cmp(&own) == wanted)
}
