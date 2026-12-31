//! The words of the rules about attacking and blocking.

use super::super::Governed;
use super::super::blocked_by::blocked_by_words;
use super::super::spell_words::spells;

/// [`super::super::RuleChange::words`] of a combat requirement, restriction or cost to attack.
#[allow(
    clippy::too_many_lines,
    reason = "one exhaustive match, an arm per rule change"
)]
pub(super) fn combat_words(what: Governed) -> String {
    match what {
        Governed::MustBlock(_) => {
            "with creatures that all creatures able to block must block".to_owned()
        }
        Governed::MustBeBlocked(_) => "with creatures that must be blocked if able".to_owned(),
        Governed::RequireBlock { .. } => {
            "with creatures that must be blocked by a matching creature if able".to_owned()
        }
        Governed::MustBlockBy { .. } => {
            "with creatures that all matching creatures able to block must block".to_owned()
        }
        Governed::BeBlocked(_) => "with creatures that can't be blocked".to_owned(),
        Governed::BlockThoughTapped(_) => "with creatures that can block while tapped".to_owned(),
        Governed::PayManaValueInstead(filter) => {
            format!("paying the mana value of {} instead", spells(filter))
        }
        Governed::BlockedBy { by, .. } => blocked_by_words(by),
        Governed::BlocksOnly { .. } => {
            "with creatures restricted in what they can block".to_owned()
        }
        Governed::BlocksIfAble { .. } => {
            "with creatures that block a given attacker if able".to_owned()
        }
        Governed::ReachAgainst(..) => {
            "with creatures that can block some attackers as though they had reach".to_owned()
        }
        Governed::BlocksShadow(_) => {
            "with creatures that can block creatures with shadow".to_owned()
        }
        Governed::BlocksAsThoughShadow(_) => {
            "with creatures that can block creatures with shadow as though they had it".to_owned()
        }
        Governed::BlockDespiteLandwalk(_) => {
            "with creatures that can block creatures with landwalk".to_owned()
        }
        Governed::BlockDespite(_) => {
            "able to block creatures as though they lacked some landwalk abilities".to_owned()
        }
        Governed::AttackDespiteDefender(_) => {
            "with creatures that can attack as though they didn't have defender".to_owned()
        }
        Governed::AttackAsThoughHasty { .. } => {
            "with creatures that can attack as though they had haste".to_owned()
        }
        Governed::AttackDespiteDefenderAgainst(_) => {
            "with a creature that can attack some players as though it didn't have defender"
                .to_owned()
        }
        Governed::AssignsCombatDamage { by, .. } => by.words().to_owned(),
        Governed::MustAttack(_) => "with creatures that attack each combat if able".to_owned(),
        Governed::BlocksAnyIfAble(_) => "with creatures that block if able".to_owned(),
        Governed::AttacksOthersIfAble(_) => {
            "whom creatures attack another player rather than, each combat if able".to_owned()
        }
        Governed::MustAttackYouOrPlaneswalkers => {
            "who must attack a player or their planeswalkers each combat if able".to_owned()
        }
        Governed::AtLeastOneAttacker => {
            "who must attack with at least one creature each combat if able".to_owned()
        }
        Governed::AllAttackIfAnyDoes => {
            "whose creatures all attack if able once one attacks".to_owned()
        }
        Governed::AllAttackIfAnyMatchingDoes(_) => {
            "whose creatures of some kind all attack if able once one of them attacks".to_owned()
        }
        Governed::AllAttackIfThisDoes => {
            "whose creatures all attack if able once a given one attacks".to_owned()
        }
        Governed::AttacksPlayerIfAble(_) => {
            "with creatures that attack a player this turn if able".to_owned()
        }
        Governed::AttacksPermanentIfAble(..) => {
            "with creatures that attack a given permanent if able".to_owned()
        }
        Governed::PlayersCreaturesAttackPermanentIfAble(_) => {
            "whose creatures attack a given permanent if able".to_owned()
        }
        Governed::PlayersCreaturesAttackYouIfAble => {
            "whose creatures attack a given player if able".to_owned()
        }
        Governed::AttackEachOther => {
            "whose creatures attack another chosen player each combat if able".to_owned()
        }
        Governed::AttacksIfOthersAttack(_) => {
            "with creatures that attack if able once another creature attacks".to_owned()
        }
        Governed::UnlessOthers { others, .. } => {
            format!("with creatures that can't attack or block without {others} others")
        }
        Governed::Goaded | Governed::GoadedMatching(_) => "with goaded creatures".to_owned(),
        Governed::Alone { .. } => "with creatures that can't attack or block alone".to_owned(),
        Governed::UnlessGreaterPower { .. } => {
            "with creatures that can't attack or block without greater power".to_owned()
        }
        Governed::UnlessAlso { with, .. } => {
            format!("with creatures that can't attack or block unless one of {with:?} also does")
        }
        Governed::OnlyTheseAttack(_) => "of whose creatures only some can attack".to_owned(),
        Governed::OnlyTheseBlock(_) => "of whose creatures only some can block".to_owned(),
        Governed::OnlyAttacksAlone(_) => "with creatures that can only attack alone".to_owned(),
        Governed::CombatLimit {
            attackers,
            blockers,
        } => {
            let limit = |n: Option<u8>, verb| n.map(|n| format!("at most {n} {verb}")).into_iter();
            let limits: Vec<String> = limit(attackers, "attacking")
                .chain(limit(blockers, "blocking"))
                .collect();
            format!("with {} creatures each combat", limits.join(" and "))
        }
        Governed::AttackLimitAgainst(_, most) => {
            format!("who attack one player with at most {most} creatures each combat")
        }
        Governed::AttackCost(cost) => {
            format!("attacked only by creatures whose controller pays {cost:?} for each")
        }
        Governed::AttackCostBy(amount) => {
            format!("attacked only by creatures whose controller pays {amount:?} mana for each")
        }
        Governed::AttackCostWithPlaneswalkers(cost) => format!(
            "attacked, with their planeswalkers, only by creatures whose controller pays {cost:?} \
             for each"
        ),
        Governed::AttackCostWithPlaneswalkersBy(amount) => format!(
            "attacked, with their planeswalkers, only by creatures whose controller pays \
             {amount:?} mana for each"
        ),
        Governed::AttackCostAnywhereBy(amount) => {
            format!("attacking only if they pay {amount:?} mana for each creature")
        }
        Governed::AttackTaxPerCounter => {
            "attacked by creatures whose controller pays {1} for each counter on them".to_owned()
        }
        Governed::WalkerAttackTax(cost) => format!(
            "whose planeswalkers are attacked only by creatures whose controller pays {cost} mana \
             for each"
        ),
        Governed::AttackLifeCost { life, .. } => format!(
            "attacked, with their planeswalkers, only by creatures whose controller pays {life} \
             life for each"
        ),
        Governed::AttackNearest(direction) => format!(
            "attacking only the nearest opponent {} and their planeswalkers",
            direction.way()
        ),
        Governed::AttackHighestLifeOpponent => {
            "with a creature that attacks their opponent with the most life if able".to_owned()
        }
        Governed::AttackCostPart { .. } => {
            "with creatures that attack only if their controller pays a cost".to_owned()
        }
        Governed::AttackOrBlockCostPart(_) => {
            "with creatures that attack or block only if their controller pays a cost".to_owned()
        }
        Governed::BlockCost(cost) => {
            format!("with creatures that block only if their controller pays {cost:?} for each")
        }
        Governed::BlockCostAgainst { .. } => {
            "with creatures that block some attackers only if their controller pays a cost"
                .to_owned()
        }
        Governed::AttackCostOn(objects, cost) => {
            format!("with {objects:?} attacking only if their controller pays {cost:?}")
        }
        Governed::BlockCostBy(amount) => format!(
            "with creatures that block only if their controller pays {amount:?} mana for each"
        ),
        Governed::CombatCostOn(objects, cost) => {
            format!("with {objects:?} attacking or blocking only if their controller pays {cost:?}")
        }
        Governed::CombatCostOnBy(objects, amount) => format!(
            "with {objects:?} attacking or blocking only if their controller pays {amount:?} mana"
        ),
        Governed::ChooseBlocks(_) => "whose blocks another player chooses".to_owned(),
        Governed::AttackerChoosesBlocks => "whose blocks the attacking player chooses".to_owned(),
        Governed::BlocksByRandomPiles => "whose blockers are put in random piles".to_owned(),
        Governed::ChooseAttackers(_) => "whose attackers another player chooses".to_owned(),
        Governed::CastSpells(_)
        | Governed::SpellCap { .. }
        | Governed::CastNamed(_)
        | Governed::CastFromZone { .. }
        | Governed::PlayFromZone { .. }
        | Governed::Enter(_)
        | Governed::EnterFromZone { .. }
        | Governed::TakeStep(_)
        | Governed::TakePhase(_)
        | Governed::ActivateLoyaltyAbilities(_)
        | Governed::Block(_)
        | Governed::UntapInUntapStep(_)
        | Governed::BlockAnyNumber(_)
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
        | Governed::Player(_)
        | Governed::PlayerProtection(_)
        | Governed::LoyaltyCosts(_)
        | Governed::MorphCost(_)
        | Governed::ExtraLoyaltyActivations(_)
        | Governed::ExtraPowerUpActivations(_)
        | Governed::ExtraDevotion(_)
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
        | Governed::PlayFromHandOf { .. }
        | Governed::PlayOtherGraveyardsAsYours
        | Governed::PlayOpponentLibraryTop { .. }
        | Governed::CastFromGraveyard { .. }
        | Governed::CastOnceFromGraveyard { .. }
        | Governed::CastOnceFromGraveyardOf { .. }
        | Governed::CastFromOwnGraveyardExiling(_)
        | Governed::CastTopOfOwnGraveyardExiling(_)
        | Governed::CastFromGraveyardForLife(_)
        | Governed::CastFromAnyGraveyard { .. }
        | Governed::PlayFromExile { .. }
        | Governed::CastFromExile { .. }
        | Governed::PlayFromExileOnceEachTurn { .. }
        | Governed::PlayFromYourExile { .. }
        | Governed::SpendAnyTypeToCast(_)
        | Governed::SpendAnyTypeToActivate(_)
        | Governed::SpendColorAsAnyColor(..)
        | Governed::Equip(_)
        | Governed::SpendAsAnyColorToCast(_)
        | Governed::SpendAnyTypeForOneSpell
        | Governed::SpendAsAnyColorForAnything
        | Governed::SpendOnlyAs { .. }
        | Governed::SpendColorAsColor { .. }
        | Governed::SpendAsAnyColor(_)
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
        | Governed::CrewsWith { .. } => unreachable!("a combat rule"),
    }
}
