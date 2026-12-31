//! The combat requirements, restrictions, and costs to attack and to block, a game's cards may
//! say, and the shapes of them the combat declarations can check (see [CR 508.1c], see
//! [CR 508.1d], see [CR 509.1b], see [CR 509.1c]).
//!
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//! [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
//! [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
//!
//! Implements: none. Classifies combat rule changes described by card definitions.

mod attacking;
mod blocking;
mod costs;

use vellum_card::{Governed, Objects, Players, RuleChange, When};

use super::filters::of_a_permanent;
use super::{RuleKind, Unchecked};

/// Whether `players` is allowed on a `Governed::CastSpells` rule with `when`. A resolving effect may
/// ban its target's owner or controller from casting: "Counter target spell. Its controller can't
/// cast spells this turn." A static ability of an Aura may ban whoever controls what it enchants:
/// "Enchanted creature's controller can't cast creature spells."
pub(super) const fn cast_spells_players_allowed(
    players: Players,
    when: When,
    supported_players: bool,
) -> bool {
    let named = matches!(
        players,
        Players::Target(_) | Players::ThatPlayer | Players::DamagedThisWay
    ) || matches!(when, When::Never)
        && matches!(
            players,
            Players::OwnerOf(Objects::Target(_)) | Players::ControllerOf(Objects::Target(_))
        );
    let attackers = matches!(when, When::Never)
        && matches!(
            players,
            Players::ControllerOf(Objects::AttachedTo)
                | Players::OpponentsWhoAttackedYou
                | Players::OpponentsWho(_)
                | Players::OpponentsControllingMore(_)
                | Players::ControllingMostPermanents
                | Players::DefendingPlayer
        );
    supported_players || named || attackers
}

/// Classifies `Governed::Attack(Objects::All { zone: Zone::Battlefield, .. })` with
/// `When::Never`: "you" gives [`RuleKind::CreaturesCantAttack`], and other supported players,
/// [`Players::OpponentsWho`] or the player a resolving effect targets ("creatures that player
/// controls can't attack this turn") give the player rule [`RuleKind::PlayerCantAttack`].
///
/// "Other creatures can't attack", of all but what an effect names, is
/// [`RuleKind::CreaturesCantAttack`] for its target too: the effect keeps which those are.
pub(super) fn of_creatures_cant_attack(
    rule: &RuleChange,
    supported_players: bool,
) -> Result<RuleKind, Unchecked> {
    let players = rule.players;
    if matches!(players, Players::You)
        || matches!(players, Players::Target(_)) && rule.what.spares_those()
    {
        Ok(RuleKind::CreaturesCantAttack)
    } else if supported_players || matches!(players, Players::OpponentsWho(_) | Players::Target(_))
    {
        Ok(RuleKind::PlayerCantAttack)
    } else {
        Err(Unchecked::Players)
    }
}

/// "Creatures can't attack you", for the controller of the permanent that says it. "Creatures they
/// control can't attack you this turn" is for the player whom a resolving effect names.
pub(super) fn of_creatures_cant_attack_you(rule: &RuleChange) -> Result<RuleKind, Unchecked> {
    let named = matches!(
        (rule.what, rule.players),
        (
            Governed::AttackYou(_)
                | Governed::AttackYouOrYourPlaneswalkers(_)
                | Governed::AttackYouOrYourPermanents(_),
            Players::ThatPlayer
        ) | (
            // "If a player does, creatures that player controls can't attack you", of each player
            // who controls one of the permanents the instruction before acted on.
            Governed::AttackYouOrYourPlaneswalkers(_),
            Players::ControllerOf(Objects::Those)
        )
    );
    if named {
        Ok(RuleKind::CantAttackYou)
    } else {
        for_controller(rule, RuleKind::CantAttackYou)
    }
}

/// [`RuleKind::of`] for a combat requirement, restriction or cost to attack: the shapes the
/// combat declarations find, each made with [`When::AsUsual`].
#[allow(
    clippy::too_many_lines,
    reason = "every combat rule change is classified explicitly"
)]
pub(super) fn of_combat(rule: &RuleChange) -> Result<RuleKind, Unchecked> {
    if rule.when != When::AsUsual {
        return Err(Unchecked::Rule);
    }
    match rule.what {
        Governed::MustBlock(..)
        | Governed::MustBeBlocked(..)
        | Governed::RequireBlock { .. }
        | Governed::MustBlockBy { .. }
        | Governed::BeBlocked(..)
        | Governed::BlockedBy { .. }
        | Governed::BlocksOnly { .. }
        | Governed::ReachAgainst(..)
        | Governed::BlocksShadow(..)
        | Governed::BlocksAsThoughShadow(..)
        | Governed::BlockThoughTapped(..)
        | Governed::BlockDespiteLandwalk(..)
        | Governed::BlockDespite(..)
        | Governed::BlocksAnyIfAble(..)
        | Governed::AttackerChoosesBlocks
        | Governed::BlocksIfAble { .. }
        | Governed::BlocksByRandomPiles
        | Governed::AssignsCombatDamage { .. } => blocking::of(rule),
        Governed::AttackDespiteDefender(..)
        | Governed::AttackAsThoughHasty { .. }
        | Governed::AttackDespiteDefenderAgainst(..)
        | Governed::MustAttack(..)
        | Governed::AttacksPlayerIfAble(..)
        | Governed::AttacksPermanentIfAble(..)
        | Governed::PlayersCreaturesAttackPermanentIfAble(..)
        | Governed::PlayersCreaturesAttackYouIfAble
        | Governed::AttackEachOther
        | Governed::AttacksOthersIfAble(..)
        | Governed::MustAttackYouOrPlaneswalkers
        | Governed::AtLeastOneAttacker
        | Governed::AllAttackIfAnyDoes
        | Governed::AllAttackIfAnyMatchingDoes(..)
        | Governed::AllAttackIfThisDoes
        | Governed::AttacksIfOthersAttack(..)
        | Governed::Goaded
        | Governed::GoadedMatching(..)
        | Governed::AttackLimitAgainst(..)
        | Governed::AttackNearest(..)
        | Governed::AttackHighestLifeOpponent => attacking::of(rule),
        // "You choose how those creatures block" and "You choose which creatures attack this turn":
        // for the players whose creatures they are.
        what @ (Governed::ChooseBlocks(Players::You) | Governed::ChooseAttackers(Players::You)) => {
            if matches!(
                rule.players,
                Players::You | Players::EachOpponent | Players::EachPlayer
            ) {
                Ok(if let Governed::ChooseBlocks(_) = what {
                    RuleKind::ChooseBlocks
                } else {
                    RuleKind::ChooseAttackers
                })
            } else {
                Err(Unchecked::Players)
            }
        }
        // Of the creature with the ability, or of the one that the permanent with it is attached to
        // ("Enchanted creature ... can't attack alone."), whoever controls that creature.
        Governed::Alone {
            attack,
            block,
            creatures: Objects::This | Objects::AttachedTo,
        }
        | Governed::UnlessGreaterPower {
            attack,
            block,
            creatures: Objects::This | Objects::AttachedTo,
        } if attack || block => for_controller(rule, RuleKind::Alone),
        Governed::UnlessOthers {
            attack,
            block,
            creatures: Objects::This | Objects::AttachedTo,
            others: 1..,
        } if attack || block => for_controller(rule, RuleKind::Alone),
        Governed::UnlessAlso { with, .. } => super::company::of_unless_also(rule, with),
        Governed::OnlyTheseAttack(_) | Governed::OnlyTheseBlock(_) => {
            super::company::of_piles(rule)
        }
        // Of the same creatures, or of the creature an effect names as it resolves.
        Governed::OnlyAttacksAlone(Objects::This | Objects::AttachedTo | Objects::Target(_)) => {
            for_controller(rule, RuleKind::Alone)
        }
        Governed::CombatLimit {
            attackers,
            blockers,
        } if (attackers.is_some() || blockers.is_some())
            && matches!(rule.players, Players::EachPlayer) =>
        {
            Ok(RuleKind::CombatLimit)
        }
        // "Each opponent can't block with more than one creature this combat.": each of them blocks
        // apart from the others, and has the limit alone (see CR 802.4).
        Governed::CombatLimit {
            attackers: None,
            blockers: Some(_),
        } if matches!(rule.players, Players::EachOpponent) => Ok(RuleKind::CombatLimit),
        Governed::AttackCost(_)
        | Governed::AttackCostBy(_)
        | Governed::AttackCostWithPlaneswalkers(_)
        | Governed::AttackCostWithPlaneswalkersBy(_)
        | Governed::AttackTaxPerCounter
        | Governed::WalkerAttackTax(_)
        | Governed::AttackLifeCost { .. }
        | Governed::AttackCostAnywhereBy(_)
        | Governed::AttackCostPart { .. }
        | Governed::AttackOrBlockCostPart(_)
        | Governed::BlockCost(_)
        | Governed::BlockCostAgainst { .. }
        | Governed::BlockCostBy(_)
        | Governed::CombatCostOn(..)
        | Governed::AttackCostOn(..)
        | Governed::CombatCostOnBy(..) => costs::of(rule),
        // About other creatures than a check finds it on, a restriction on nothing, or a
        // limit or a cost to block for some players only.
        Governed::Alone { .. }
        | Governed::UnlessGreaterPower { .. }
        | Governed::UnlessOthers { .. }
        | Governed::OnlyAttacksAlone(_)
        | Governed::CombatLimit { .. }
        | Governed::PayManaValueInstead(_)
        | Governed::ChooseBlocks(_)
        | Governed::ChooseAttackers(_)
        | Governed::CastSpells(_)
        | Governed::CastFromZone { .. }
        | Governed::PlayFromZone { .. }
        | Governed::Enter(_)
        | Governed::EnterFromZone { .. }
        | Governed::SpellCap { .. }
        | Governed::CastNamed(_)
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
        | Governed::MorphCost(_)
        | Governed::AlternativeCost { .. }
        | Governed::GrantWarp { .. }
        | Governed::GrantEvoke { .. }
        | Governed::GrantBlitzAtManaCost(_)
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
        | Governed::GrantOffspring { .. }
        | Governed::PayMoreForCounters { .. }
        | Governed::GrantReplicate(_)
        | Governed::GrantReplicateCost { .. }
        | Governed::Player(_)
        | Governed::PlayerProtection(_)
        | Governed::LoyaltyCosts(_)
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
        | Governed::CrewsWith { .. } => Err(Unchecked::Rule),
    }
}

/// `kind`, a change asked of the permanent it is about, if it is for "you", the permanent's
/// controller.
pub(super) fn for_controller(rule: &RuleChange, kind: RuleKind) -> Result<RuleKind, Unchecked> {
    if matches!(rule.players, Players::You) {
        Ok(kind)
    } else {
        Err(Unchecked::Players)
    }
}

/// The kind of "can block an additional creature each combat", said of the creature with the
/// ability, of the one it is attached to, of one an effect targets, or of the creatures a filter
/// accepts. The filter is read of each blocker, for the controller of the permanent that says it.
/// One with a counted number is never of a target: a resolved effect would have to keep the number.
pub(super) fn of_more_blocks(what: Governed) -> Result<RuleKind, Unchecked> {
    let (blockers, counted) = if let Governed::BlockAdditional(blockers, 1..) = what {
        (blockers, false)
    } else if let Governed::BlockAdditionalAmount(blockers, amount) = what
        && !amount.needs_a_resolution()
    {
        // Read anew at each declaration, for the permanent that says it.
        (blockers, true)
    } else {
        return Err(Unchecked::Rule);
    };
    if let Some(group) = what.group() {
        if !of_a_permanent(group.filter) {
            return Err(Unchecked::Filter);
        }
    } else if !(matches!(blockers, Objects::This | Objects::AttachedTo)
        || matches!(blockers, Objects::Target(_)) && !counted)
    {
        return Err(Unchecked::Rule);
    }
    Ok(RuleKind::BlockAdditional)
}
