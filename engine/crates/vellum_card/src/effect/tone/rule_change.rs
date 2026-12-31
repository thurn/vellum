//! Whether a change of the rules helps or harms what a target chose.

use super::{ToneAcc, is_target_obj, is_target_player, last_of, tone_if};
use crate::continuous::{Governed, PermanentRule, RuleChange, When};
use crate::effect::{Objects, Players};
use crate::index::SpecIx;
use crate::target::TargetTone;

pub(super) fn rule_change_tone(rule: &RuleChange, target: Option<SpecIx>) -> ToneAcc {
    let matches_obj = |objects: Objects| match target {
        Some(spec) => is_target_obj(objects, spec),
        None => matches!(objects, Objects::AttachedTo),
    };
    let matches_player = |players: Players| match target {
        Some(spec) => is_target_player(players, spec),
        None => matches!(players, Players::Enchanted),
    };
    let restricting = matches!(rule.when, When::Never);
    let harmful = ToneAcc::One(TargetTone::Harmful);
    let helpful = ToneAcc::One(TargetTone::Beneficial);
    match rule.what {
        Governed::Block(objects)
        | Governed::Attack(objects)
        | Governed::AttackOrBlock(objects)
        | Governed::UntapInUntapStep(objects)
        | Governed::CantPhaseIn(objects)
        | Governed::CantPhaseOut(objects)
        | Governed::CantUntap(objects)
        | Governed::ActivateLoyaltyAbilities(objects)
        | Governed::ActivateAbilitiesOf(objects)
            if restricting && matches_obj(objects) =>
        {
            harmful
        }
        Governed::ActivateAbilities {
            sources: crate::continuous::AbilitySources::AttachedTo,
            ..
        }
        | Governed::ActivateTapAbilities(crate::continuous::AbilitySources::AttachedTo)
            if restricting && target.is_none() =>
        {
            harmful
        }
        Governed::BeBlocked(objects) if restricting && matches_obj(objects) => helpful,
        Governed::BlockAnyNumber(objects)
        | Governed::BlockAdditional(objects, _)
        | Governed::BlockAdditionalAmount(objects, _)
        | Governed::BlockThoughTapped(objects)
        | Governed::AttackDespiteDefender(objects)
        | Governed::AttackAsThoughHasty {
            creatures: objects, ..
        }
        | Governed::TriggersAgain {
            sources: crate::TriggerSources::Object(objects),
            ..
        } if matches_obj(objects) => helpful,
        Governed::OfPermanents {
            permanents,
            rule: PermanentRule::CantGetAnyCounters,
        } if matches_obj(permanents) => harmful,
        Governed::TakeStep(_)
        | Governed::PlayLandsNamed(_)
        | Governed::PlayMatchingLands(_)
        | Governed::TakePhase(_)
        | Governed::PlayLands
        | Governed::CycleCards
        | Governed::GetAnyCounters
        | Governed::ActivateAbilitiesExceptManaAndLoyalty(_)
            if restricting && matches_player(rule.players) =>
        {
            harmful
        }
        // "[This] can be the target of spells and abilities controlled by target player": only that
        // player can do more than before.
        Governed::IgnoreShroud(_) if matches_player(rule.players) => helpful,
        // "Kang and that creature are goaded": it has to attack somebody.
        Governed::GoadedMatching(o) => tone_if(matches_obj(last_of(o)), TargetTone::Harmful),
        // "Creatures target opponent controls attack this turn if able."
        Governed::MustAttack(_) if matches_player(rule.players) => harmful,
        Governed::Block(_)
        | Governed::Attack(_)
        | Governed::AttackOrBlock(_)
        | Governed::AttackYouOrYourPlaneswalkers(_)
        | Governed::AttackYouOrYourPermanents(_)
        | Governed::AttackPlayersOrPlaneswalkers(..)
        | Governed::AttackYou(_)
        | Governed::AttackItsOwner(_)
        | Governed::AttackItsOwnerOrPlaneswalkers(_)
        | Governed::CannotRepeatDefender
        | Governed::AttackLimitAgainst(..)
        | Governed::UntapInUntapStep(_)
        | Governed::ActivateLoyaltyAbilities(_)
        | Governed::ActivateAbilities { .. }
        | Governed::ActivateAbilitiesExceptManaAndLoyalty(_)
        | Governed::ActivateTapAbilities(_)
        | Governed::ActivateAbilitiesOf(_)
        | Governed::BeBlocked(_)
        | Governed::BlockAnyNumber(_)
        | Governed::BlockAdditional(..)
        | Governed::BlockAdditionalAmount(..)
        | Governed::BlockThoughTapped(_)
        | Governed::AttackDespiteDefender(_)
        | Governed::AttackAsThoughHasty { .. }
        | Governed::AttackDespiteDefenderAgainst(_)
        | Governed::TakeStep(_)
        | Governed::TakePhase(_)
        | Governed::LegendRule(_)
        | Governed::RemoveDamageInCleanup(_)
        | Governed::BeSacrificed(_)
        | Governed::Regenerate(_)
        | Governed::PreventOrRedirectDamageTo(_)
        | Governed::CantPhaseIn(_)
        | Governed::CantPhaseOut(_)
        | Governed::CantUntap(_)
        | Governed::BecomeSuspected(_)
        | Governed::Crew(_)
        | Governed::Transform(_)
        | Governed::SpellXAtMost(_)
        | Governed::SpellXIs(_)
        | Governed::CountedAsNamedBySpell { .. }
        | Governed::CantTargetWhenCasting(_)
        | Governed::UmbraArmor(_)
        | Governed::UntapAtMost { .. }
        | Governed::UntapOnlyChosenType(_)
        | Governed::TurnFaceUp(_)
        | Governed::IgnoreHexproof(_)
        | Governed::IgnoreShroud(_)
        | Governed::BecomeEnchanted(_)
        | Governed::GainControl(_)
        | Governed::TriggerWard(_)
        | Governed::BeAttackedWithPlaneswalkers
        | Governed::CantAttackMatchingPlaneswalkers { .. }
        | Governed::PlayerBeAttacked
        | Governed::AttackPlayer(_)
        | Governed::BeAttacked(_)
        | Governed::StationsWith { .. }
        | Governed::StationsWithPowerTimes { .. }
        | Governed::CrewsWith { .. }
        | Governed::CastSpells(_)
        | Governed::SpellCap { .. }
        | Governed::CastNamed(_)
        | Governed::Counter(_)
        | Governed::CounterBy { .. }
        | Governed::CounterAny
        | Governed::DrawDuringDrawStepOf(_)
        | Governed::TargetGraveyardCards
        | Governed::TargetWithSpellsOrActivated
        | Governed::TapOthersLandsForMana
        | Governed::CantSearchLibraryByOpponents
        | Governed::SearchLibraries
        | Governed::ControlSearchAndExileFound
        | Governed::AttackingDoesntTap { .. }
        | Governed::BlockSameSector
        | Governed::CycleCards
        | Governed::MayVoteAgain
        | Governed::VotesAgain
        | Governed::ChooseVotes
        | Governed::EchoCostZero
        | Governed::LandDuringCascade
        | Governed::Ignored
        | Governed::EndedFor(_)
        | Governed::CantCauseDiscardOrSacrifice
        | Governed::CantCauseSacrifice
        | Governed::ProtectTokensFromOwnTriggers
        | Governed::CantBeTargetedByOpponents(_)
        | Governed::CantBeTargetedByOpponentsSpells { .. }
        | Governed::CantBeTargetedByOpponentsAbilities { .. }
        | Governed::CantBeTargetedByAbilities { .. }
        | Governed::CantBeTargetedByOnly(..)
        | Governed::CantBeTargetedBySpells { .. }
        | Governed::TargetedBySource(..)
        | Governed::CantTargetWithAbilities(_)
        | Governed::MustTarget(_)
        | Governed::IgnoreOpponentHexproof
        | Governed::IgnoreOpponentHexproofFor(_)
        | Governed::PreventDamage { .. }
        | Governed::PreventDamageBy { .. }
        | Governed::DamageSourceIsColorless(_)
        | Governed::SpellCosts { .. }
        | Governed::AbilityCosts(_)
        | Governed::AbilityCostsBy { .. }
        | Governed::AbilityCostPart { .. }
        | Governed::UnlockCosts(_)
        | Governed::AlternativeCost { .. }
        | Governed::PayManaValueInstead(_)
        | Governed::GrantWarp { .. }
        | Governed::GrantEvoke { .. }
        | Governed::GrantBlitzAtManaCost(_)
        | Governed::GrantOffspring { .. }
        | Governed::GrantStickerKicker { .. }
        | Governed::CastFreeOnceEachTurn { .. }
        | Governed::LifeForManaValueOnce { .. }
        | Governed::CollectEvidenceInstead { .. }
        | Governed::KeyedCost { .. }
        | Governed::GrantPayment { .. }
        | Governed::GrantCastAbility { .. }
        | Governed::GrantFirstCastAbility { .. }
        | Governed::GrantFirstCastKeyword { .. }
        | Governed::LifeForMana(_)
        | Governed::PayLifeForMana { .. }
        | Governed::LifeForLess { .. }
        | Governed::PayLifeToCastOrActivate
        | Governed::ForbidManaLifeAndNonlandSacrifice
        | Governed::ForbidLifeAndCreatureSacrifice
        | Governed::ManaAbilitiesCostLife { .. }
        | Governed::GrantEmerge { .. }
        | Governed::GrantMadness(_)
        | Governed::GrantRebound(_)
        | Governed::GrantSplitSecond(_)
        | Governed::GrantConspire(_)
        | Governed::GrantConspireFrom { .. }
        | Governed::GrantCasualty { .. }
        | Governed::PayMoreForCounters { .. }
        | Governed::GrantReplicate(_)
        | Governed::GrantReplicateCost { .. }
        | Governed::Player(_)
        | Governed::PlayerProtection(_)
        | Governed::LoyaltyCosts(_)
        | Governed::MorphCost(_)
        | Governed::ExtraLoyaltyActivations(_)
        | Governed::ExtraPowerUpActivations(_)
        | Governed::ExtraDevotion(_)
        | Governed::MaximumHandSize(_)
        | Governed::SpendAsAnyColor(_)
        | Governed::SpendAnyTypeToCast(_)
        | Governed::SpendAnyTypeToActivate(_)
        | Governed::SpendColorAsAnyColor(..)
        | Governed::Equip(_)
        | Governed::SpendAsAnyColorToCast(_)
        | Governed::SpendAnyTypeForOneSpell
        | Governed::SpendAsAnyColorForAnything
        | Governed::SpendOnlyAs { .. }
        | Governed::SpendColorAsColor { .. }
        | Governed::PlayFromExile { .. }
        | Governed::CastFromExile { .. }
        | Governed::PlayFromExileOnceEachTurn { .. }
        | Governed::PlayFromYourExile { .. }
        | Governed::MustBlock(_)
        | Governed::MustBeBlocked(_)
        | Governed::RequireBlock { .. }
        | Governed::MustBlockBy { .. }
        | Governed::BlockedBy { .. }
        | Governed::BlocksOnly { .. }
        | Governed::MustAttack(_)
        | Governed::BlocksAnyIfAble(_)
        | Governed::Goaded
        | Governed::Alone { .. }
        | Governed::UnlessGreaterPower { .. }
        | Governed::UnlessOthers { .. }
        | Governed::UnlessAlso { .. }
        | Governed::OnlyTheseAttack(_)
        | Governed::OnlyTheseBlock(_)
        | Governed::OnlyAttacksAlone(_)
        | Governed::CombatLimit { .. }
        | Governed::AttackCost(_)
        | Governed::AttackCostWithPlaneswalkers(_)
        | Governed::AttackCostBy(_)
        | Governed::AttackCostWithPlaneswalkersBy(_)
        | Governed::AttackCostAnywhereBy(_)
        | Governed::AttackTaxPerCounter
        | Governed::WalkerAttackTax(_)
        | Governed::AttackLifeCost { .. }
        | Governed::AttackNearest(_)
        | Governed::AttackHighestLifeOpponent
        | Governed::AttackCostPart { .. }
        | Governed::AttackOrBlockCostPart(_)
        | Governed::BlockCost(_)
        | Governed::BlockCostBy(_)
        | Governed::BlockCostAgainst { .. }
        | Governed::CombatCostOn(_, _)
        | Governed::AttackCostOn(_, _)
        | Governed::CombatCostOnBy(..)
        | Governed::ReachAgainst(..)
        | Governed::BlocksShadow(_)
        | Governed::BlocksAsThoughShadow(_)
        | Governed::BlockDespiteLandwalk(_)
        | Governed::BlockDespite(_)
        | Governed::ChooseBlocks(_)
        | Governed::AttackerChoosesBlocks
        | Governed::ChooseAttackers(_)
        | Governed::ExtraLandPlays(_)
        | Governed::PlayLandsNamed(_)
        | Governed::PlayMatchingLands(_)
        | Governed::PlayLands
        | Governed::PayLifeFromLibrary
        | Governed::PlayLandsFrom(_)
        | Governed::PlayMatchingLandsFrom { .. }
        | Governed::CastFromZone { .. }
        | Governed::PlayFromZone { .. }
        | Governed::Enter(_)
        | Governed::EnterFromZone { .. }
        | Governed::AttacksPlayerIfAble(_)
        | Governed::AttacksPermanentIfAble(..)
        | Governed::PlayersCreaturesAttackPermanentIfAble(_)
        | Governed::PlayersCreaturesAttackYouIfAble
        | Governed::AttackEachOther
        | Governed::BlocksByRandomPiles
        | Governed::UntapDuringUntapStepOf { .. }
        | Governed::TriggersAgain { .. }
        | Governed::EnteringCausesNoTriggers(_)
        | Governed::DyingCausesNoTriggers(_)
        | Governed::EnteringCausesNoTriggersOf { .. }
        | Governed::OfPermanents { .. }
        | Governed::GetCounters(_)
        | Governed::GetAnyCounters
        | Governed::RemoveCounters { .. }
        | Governed::VentureCap(_)
        | Governed::MoreSpellsThisTurn(_)
        | Governed::CastExiledWithThis { .. }
        | Governed::CastOwnedExiledWithThis { .. }
        | Governed::PlayExiledFreeOnceOnYourTurn
        | Governed::PlayLinkedOneSpellPerTurn
        | Governed::PlayExiledWithThis
        | Governed::LinkedCast(_)
        | Governed::PlayExiledWithThisForLess(_)
        | Governed::PlayOneExiledWithThis
        | Governed::CastOneExiledWithThis(_)
        | Governed::PlayOwnedExiledWithThis
        | Governed::CastOncePerType(_)
        | Governed::PlayOwnExiledWithThis
        | Governed::OneForeignCastFromLinkedExile
        | Governed::LinkedPlayOnOwnTurn
        | Governed::PlayOwnExiledThisTurn
        | Governed::LookAtExiledWithThis
        | Governed::AttacksOthersIfAble(_)
        | Governed::MustAttackYouOrPlaneswalkers
        | Governed::AtLeastOneAttacker
        | Governed::AllAttackIfAnyDoes
        | Governed::AllAttackIfAnyMatchingDoes(_)
        | Governed::AllAttackIfThisDoes
        | Governed::AttacksIfOthersAttack(_)
        | Governed::CastFromLibraryTop { .. }
        | Governed::CastFromLibraryTopOnceEachTurn { .. }
        | Governed::PlayFromLibraryTopOnceEachTurn { .. }
        | Governed::CastFromLibraryTopWithParts { .. }
        | Governed::CastFromLibraryTopWithHaste(_)
        | Governed::CastTopWithCounter { .. }
        | Governed::GraveyardKeyed { .. }
        | Governed::PlotFromLibraryTop
        | Governed::PlayOtherGraveyardsAsYours
        | Governed::PlayFromHandOf { .. }
        | Governed::PlayOpponentLibraryTop { .. }
        | Governed::CastFromGraveyard { .. }
        | Governed::CastOnceFromGraveyard { .. }
        | Governed::CastOnceFromGraveyardOf { .. }
        | Governed::CastFromOwnGraveyardExiling(_)
        | Governed::CastTopOfOwnGraveyardExiling(_)
        | Governed::CastFromGraveyardForLife(_)
        | Governed::CastFromAnyGraveyard { .. }
        | Governed::BlocksIfAble { .. }
        | Governed::AssignsCombatDamage { .. } => ToneAcc::None,
    }
}
