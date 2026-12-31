//! The spells a rule change about casting is about.
//!
//! Implements: none. The parent module owns the rules that stop a cast.

use vellum_card::{Governed, RuleChange};

use crate::filter::Filter;

/// The spells a rule change that governs casting is about.
///
/// # Panics
///
/// For one that governs something else, which no caller gives.
#[inline]
#[allow(
    clippy::too_many_lines,
    reason = "every governed action is matched explicitly"
)]
pub(super) fn spells_of(rule: &RuleChange) -> Filter {
    match rule.what {
        Governed::CastSpells(filter) => filter,
        Governed::CastNamed(_)
        | Governed::CastFromZone { .. }
        | Governed::PlayFromZone { .. }
        | Governed::Enter(_)
        | Governed::EnterFromZone { .. }
        | Governed::ActivateLoyaltyAbilities(_)
        | Governed::Block(_)
        | Governed::UntapInUntapStep(_)
        | Governed::LegendRule(_)
        | Governed::RemoveDamageInCleanup(_)
        | Governed::BeSacrificed(_)
        | Governed::Regenerate(_)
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
        | Governed::BlockAnyNumber(_)
        | Governed::AttackingDoesntTap { .. }
        | Governed::BlockSameSector
        | Governed::BlockAdditional(..)
        | Governed::BlockAdditionalAmount(..)
        | Governed::Attack(_)
        | Governed::AttackOrBlock(_)
        | Governed::AttackYouOrYourPlaneswalkers(_)
        | Governed::AttackYouOrYourPermanents(_)
        | Governed::AttackPlayersOrPlaneswalkers(..)
        | Governed::AttackYou(_)
        | Governed::AttackItsOwner(_)
        | Governed::AttackItsOwnerOrPlaneswalkers(_)
        | Governed::CannotRepeatDefender
        | Governed::ActivateAbilities { .. }
        | Governed::ActivateAbilitiesExceptManaAndLoyalty(_)
        | Governed::ActivateTapAbilities(_)
        | Governed::ActivateAbilitiesOf(_)
        | Governed::Counter(_)
        | Governed::CounterBy { .. }
        | Governed::SpellCap { .. }
        | Governed::SpellCosts { .. }
        | Governed::AbilityCosts(_)
        | Governed::AbilityCostsBy { .. }
        | Governed::AbilityCostPart { .. }
        | Governed::UnlockCosts(_)
        | Governed::MorphCost(_)
        | Governed::CycleCards
        | Governed::MayVoteAgain
        | Governed::VotesAgain
        | Governed::ChooseVotes
        | Governed::EchoCostZero
        | Governed::LandDuringCascade
        | Governed::AlternativeCost { .. }
        | Governed::PayManaValueInstead(_)
        | Governed::BlockThoughTapped(_)
        | Governed::GrantWarp { .. }
        | Governed::GrantEvoke { .. }
        | Governed::GrantBlitzAtManaCost(_)
        | Governed::GrantOffspring { .. }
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
        | Governed::CounterAny
        | Governed::DrawDuringDrawStepOf(_)
        | Governed::TargetGraveyardCards
        | Governed::TargetWithSpellsOrActivated
        | Governed::TapOthersLandsForMana
        | Governed::CantSearchLibraryByOpponents
        | Governed::SearchLibraries
        | Governed::ControlSearchAndExileFound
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
        | Governed::TakeStep(_)
        | Governed::TakePhase(_)
        | Governed::Player(_)
        | Governed::PlayerProtection(_)
        | Governed::LoyaltyCosts(_)
        | Governed::ExtraLoyaltyActivations(_)
        | Governed::ExtraPowerUpActivations(_)
        | Governed::ExtraDevotion(_)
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
        | Governed::BeBlocked(_)
        | Governed::ReachAgainst(..)
        | Governed::BlocksShadow(_)
        | Governed::BlocksAsThoughShadow(_)
        | Governed::BlockDespiteLandwalk(_)
        | Governed::BlockDespite(_)
        | Governed::AttackDespiteDefender(_)
        | Governed::AttackAsThoughHasty { .. }
        | Governed::AttackDespiteDefenderAgainst(_)
        | Governed::MustAttack(_)
        | Governed::BlocksAnyIfAble(_)
        | Governed::AttacksPlayerIfAble(_)
        | Governed::AttacksPermanentIfAble(..)
        | Governed::PlayersCreaturesAttackPermanentIfAble(_)
        | Governed::PlayersCreaturesAttackYouIfAble
        | Governed::AttackEachOther
        | Governed::AttacksOthersIfAble(_)
        | Governed::MustAttackYouOrPlaneswalkers
        | Governed::AtLeastOneAttacker
        | Governed::AttackLimitAgainst(..)
        | Governed::AllAttackIfAnyDoes
        | Governed::AllAttackIfAnyMatchingDoes(_)
        | Governed::AllAttackIfThisDoes
        | Governed::AttacksIfOthersAttack(_)
        | Governed::GoadedMatching(_)
        | Governed::Goaded
        | Governed::Alone { .. }
        | Governed::UnlessGreaterPower { .. }
        | Governed::UnlessOthers { .. }
        | Governed::UnlessAlso { .. }
        | Governed::OnlyTheseAttack(_)
        | Governed::OnlyTheseBlock(_)
        | Governed::OnlyAttacksAlone(_)
        | Governed::CombatLimit { .. }
        | Governed::BlockedBy { .. }
        | Governed::BlocksOnly { .. }
        | Governed::BlocksIfAble { .. }
        | Governed::AssignsCombatDamage { .. }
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
        | Governed::BlockCostAgainst { .. }
        | Governed::BlockCostBy(_)
        | Governed::CombatCostOn(_, _)
        | Governed::AttackCostOn(_, _)
        | Governed::CombatCostOnBy(..)
        | Governed::ChooseBlocks(_)
        | Governed::AttackerChoosesBlocks
        | Governed::BlocksByRandomPiles
        | Governed::ChooseAttackers(_)
        | Governed::MaximumHandSize(_)
        | Governed::ExtraLandPlays(_)
        | Governed::PlayLandsNamed(_)
        | Governed::PlayMatchingLands(_)
        | Governed::PlayLands
        | Governed::PayLifeFromLibrary
        | Governed::PlayLandsFrom(_)
        | Governed::PlayMatchingLandsFrom { .. }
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
        | Governed::CastFromAnyGraveyard { .. } => unreachable!("a rule change about casting"),
    }
}
