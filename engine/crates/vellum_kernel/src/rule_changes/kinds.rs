//! Which kinds of rule change apply to players, belong to combat or read their maker.
//!
//! Implements: none. Classifies rule-change kinds for the parent module.

use vellum_card::Governed;

use super::RuleKind;

impl RuleKind {
    pub(super) const fn index(self) -> usize {
        self as usize
    }

    pub(super) const COUNT: usize = Self::DamageSourceIsColorless as usize + 1;

    /// The kind of a rule that gives a keyword or additional payment to the spells or cards a
    /// filter accepts, which asks only for their characteristics: rebound, split second, conspire,
    /// casualty, madness, emerge, replicate or paying extra mana for counters.
    pub(super) const fn giving_keyword(what: &Governed) -> RuleKind {
        if matches!(what, Governed::GrantRebound(_)) {
            RuleKind::GrantRebound
        } else if matches!(what, Governed::GrantSplitSecond(_)) {
            RuleKind::GrantSplitSecond
        } else if matches!(
            what,
            Governed::GrantConspire(_) | Governed::GrantConspireFrom { .. }
        ) {
            RuleKind::GrantConspire
        } else if matches!(what, Governed::GrantCasualty { .. }) {
            RuleKind::GrantCasualty
        } else if matches!(what, Governed::GrantOffspring { .. }) {
            RuleKind::GrantOffspring
        } else if matches!(what, Governed::GrantStickerKicker { .. }) {
            RuleKind::GrantStickerKicker
        } else if matches!(what, Governed::GrantMadness(_)) {
            RuleKind::GrantMadness
        } else if matches!(
            what,
            Governed::GrantReplicate(_) | Governed::GrantReplicateCost { .. }
        ) {
            RuleKind::GrantReplicate
        } else if matches!(what, Governed::PayMoreForCounters { .. }) {
            RuleKind::PayMoreForCounters
        } else {
            RuleKind::GrantEmerge
        }
    }

    /// Whether a change of this kind stops activating the abilities of some or of all sources, so
    /// that listing activations tests one set.
    pub(super) const fn prohibits_activation(self) -> bool {
        matches!(
            self,
            RuleKind::CantActivateNamed
                | RuleKind::CantActivateFiltered
                | RuleKind::CantActivateMana
                | RuleKind::CantActivateNamedMana
                | RuleKind::CantActivateExceptLoyalty
                | RuleKind::CantActivateAny
                | RuleKind::CantActivateOn
                | RuleKind::CantCycleCards
        )
    }

    /// Whether a change of this kind applies to players, who are found with the layers; a
    /// change of any other kind is asked of the permanent with the ability.
    #[inline]
    pub const fn of_players(self) -> bool {
        matches!(
            self,
            RuleKind::CastOnlyAsSorcery
                | RuleKind::CastAsInstant
                | RuleKind::CastMarked
                | RuleKind::CantCast
                | RuleKind::PlayerCantAttack
                | RuleKind::CantActivateNamed
                | RuleKind::CantActivateFiltered
                | RuleKind::CantActivateMana
                | RuleKind::CantActivateNamedMana
                | RuleKind::CantActivateExceptLoyalty
                | RuleKind::CantActivateAny
                | RuleKind::CantCycleCards
                | RuleKind::ExtraVotes
                | RuleKind::ChoosesVotes
                | RuleKind::EchoCostZero
                | RuleKind::LandDuringCascade
                | RuleKind::CantCastNamed
                | RuleKind::SpellCap
                | RuleKind::SpellsCantBeCountered
                | RuleKind::CantCastFromZone
                | RuleKind::CantEnterFromZone
                | RuleKind::AlternativeCost
                | RuleKind::KeyedCost
                | RuleKind::GrantPayment
                | RuleKind::GrantCastAbility
                | RuleKind::LifeForMana
                | RuleKind::PayLifeForMana
                | RuleKind::GrantEmerge
                | RuleKind::GrantMadness
                | RuleKind::GrantRebound
                | RuleKind::GrantSplitSecond
                | RuleKind::GrantConspire
                | RuleKind::GrantCasualty
                | RuleKind::GrantOffspring
                | RuleKind::GrantStickerKicker
                | RuleKind::PayMoreForCounters
                | RuleKind::GrantReplicate
                | RuleKind::Player
                | RuleKind::CantPreventDamage
                | RuleKind::PreventDamageBy
                | RuleKind::DamageSourceIsColorless
                | RuleKind::SkipStep
                | RuleKind::SpendAsAnyColor
                | RuleKind::SpendAnyTypeForOneSpell
                | RuleKind::SpendAnyTypeToCast
                | RuleKind::SpendAsAnyColorToCast
                | RuleKind::SpendAsAnyColorForAnything
                | RuleKind::CombatLimit
                | RuleKind::BlocksSameSector
                | RuleKind::AttackCost
                | RuleKind::BlockCost
                | RuleKind::CombatCostOn
                | RuleKind::ChooseBlocks
                | RuleKind::BlocksByRandomPiles
                | RuleKind::ChooseAttackers
                | RuleKind::AttacksOthers
                | RuleKind::MaximumHandSize
                | RuleKind::UnlockCost
                | RuleKind::MorphCost
                | RuleKind::ExtraLandPlays
                | RuleKind::CantPlayLands
                | RuleKind::CantPlayLandsNamed
                | RuleKind::ExtraLoyaltyActivations
                | RuleKind::ExtraPowerUpActivations
                | RuleKind::CantActivatePowerUp
                | RuleKind::PlayLandsFrom
                | RuleKind::CastFromLibraryTop
                | RuleKind::PlotFromLibraryTop
                | RuleKind::PlayOpponentLibraryTop
                | RuleKind::PlayFromHandOf
                | RuleKind::PlaysOtherGraveyards
                | RuleKind::CastFromGraveyard
                | RuleKind::GraveyardKeyed
                | RuleKind::PayLife
                | RuleKind::CantPayLifeToCast
                | RuleKind::ForbidManaLifeAndNonlandSacrifice
                | RuleKind::PlayerCantBeAttacked
                | RuleKind::EquipAsInstant
                | RuleKind::FirstEquipIsFree
                | RuleKind::CantGetCounters
                | RuleKind::CantTargetGraveyardCards
                | RuleKind::CantTargetWithSpellsOrActivated
                | RuleKind::TapsOthersLands
                | RuleKind::VentureCap
                | RuleKind::CantSearchLibraryByOpponents
                | RuleKind::CantCauseDiscardOrSacrifice
                | RuleKind::ProtectsTokensFromOwnTriggers
                | RuleKind::IgnoresOpponentHexproof
                | RuleKind::CantActivateLoyalty
        )
    }

    /// Whether a change of this kind lets players play cards from another zone, which is asked
    /// only as they are offered what they may play. Its static ability may have a condition that
    /// the layers don't read ([`crate::static_ability::reads_as_asked`]).
    #[inline]
    pub(crate) const fn permits_playing(self) -> bool {
        matches!(
            self,
            RuleKind::PlayLandsFrom
                | RuleKind::CastFromLibraryTop
                | RuleKind::PlotFromLibraryTop
                | RuleKind::PlayOpponentLibraryTop
                | RuleKind::CastFromGraveyard
                | RuleKind::GraveyardKeyed
                | RuleKind::PlaysOtherGraveyards
        )
    }

    /// Whether a change of this kind keeps creatures from attacking, or from attacking some player
    /// (see CR 508.1c), so that the declaration of attackers asks of each creature.
    #[inline]
    pub(super) const fn restricts_attacks(self) -> bool {
        matches!(
            self,
            RuleKind::CantAttack
                | RuleKind::CreaturesCantAttack
                | RuleKind::PlayerCantAttack
                | RuleKind::CantAttackYou
                | RuleKind::PlayerCantBeAttacked
                | RuleKind::IgnoresDefenderAgainst
                // It keeps a sick creature from the players it doesn't name.
                | RuleKind::AttacksAsThoughHasty
        )
    }

    /// Whether a change of this kind makes attacking or blocking cost something. Each permanent
    /// that makes one adds its cost, so its condition is kept for the declarations, which count
    /// only the permanents whose condition holds.
    #[inline]
    pub(super) const fn costs_in_combat(self) -> bool {
        matches!(
            self,
            RuleKind::AttackCost | RuleKind::BlockCost | RuleKind::CombatCostOn
        )
    }

    /// Whether a change of this kind is a combat requirement or restriction, or a cost to
    /// attack or block, which the declarations of attackers and blockers read (see [CR 508.1c], see
    /// [CR 508.1d], see [CR 509.1b], see [CR 509.1c]).
    ///
    /// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
    /// [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
    /// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
    /// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
    #[inline]
    pub const fn is_combat(self) -> bool {
        matches!(
            self,
            RuleKind::MustBlock
                | RuleKind::MustBeBlocked
                | RuleKind::RequireBlock
                | RuleKind::MustBlockBy
                | RuleKind::BeBlocked
                | RuleKind::BlockedBy
                | RuleKind::IgnoresDefender
                | RuleKind::IgnoresDefenderAgainst
                | RuleKind::AttacksAsThoughHasty
                | RuleKind::BlocksOnly
                | RuleKind::BlocksIfAble
                | RuleKind::BlocksAnyIfAble
                | RuleKind::AssignsCombatDamage
                | RuleKind::MustAttack
                | RuleKind::AttacksPermanent
                | RuleKind::AttacksIfOthersAttack
                | RuleKind::AllAttackIfThisDoes
                | RuleKind::Goaded
                | RuleKind::Alone
                | RuleKind::CombatLimit
                | RuleKind::BlocksSameSector
                | RuleKind::AttackCost
                | RuleKind::BlockCost
                | RuleKind::CombatCostOn
                | RuleKind::ChooseBlocks
                | RuleKind::ChooseAttackers
                | RuleKind::AttacksOthers
                | RuleKind::AttacksHostsController
                | RuleKind::MustAttackYouOrPlaneswalkers
                | RuleKind::AllAttackIfAnyDoes
                | RuleKind::PlayerAttackersLimited
                | RuleKind::CantBeAttacked
                | RuleKind::AttackersLimited
                | RuleKind::ReachAgainst
                | RuleKind::BlocksShadow
                | RuleKind::BlockThoughTapped
                | RuleKind::BlocksDespiteLandwalk
                | RuleKind::LandwalkIgnored
                | RuleKind::AttackCostPart
                | RuleKind::BlockCostAgainst
        )
    }

    /// The combat kinds asked of the creature they are about ([`RuleKind::is_combat`]): the
    /// kinds read by the combat requirements and restrictions walker. A ban on attacking
    /// uses its own rule set, shared by static and temporary prohibitions.
    pub const OF_A_CREATURE_IN_COMBAT: [RuleKind; 25] = [
        RuleKind::MustBlock,
        RuleKind::MustBeBlocked,
        RuleKind::RequireBlock,
        RuleKind::MustBlockBy,
        RuleKind::BeBlocked,
        RuleKind::BlockedBy,
        RuleKind::IgnoresDefender,
        RuleKind::IgnoresDefenderAgainst,
        RuleKind::AttacksAsThoughHasty,
        RuleKind::BlocksOnly,
        RuleKind::MustAttack,
        RuleKind::AttacksPermanent,
        RuleKind::AttacksIfOthersAttack,
        RuleKind::AllAttackIfThisDoes,
        RuleKind::Goaded,
        RuleKind::Alone,
        RuleKind::BlocksIfAble,
        RuleKind::BlocksAnyIfAble,
        RuleKind::AssignsCombatDamage,
        RuleKind::AttackCostPart,
        RuleKind::CombatCostOn,
        RuleKind::ReachAgainst,
        RuleKind::BlocksShadow,
        RuleKind::BlockThoughTapped,
        RuleKind::BlocksDespiteLandwalk,
    ];

    /// Whether a resolving effect may start a change of this kind about a permanent
    /// ([`RuleKind::OF_A_CREATURE_IN_COMBAT`], [`RuleKind::CantAttack`],
    /// [`RuleKind::CantBlock`], [`RuleKind::StaysTapped`], which the untap step reads of
    /// each permanent, [`RuleKind::CantPhaseIn`], [`RuleKind::PermanentCantGetAnyCounters`], which
    /// putting a counter on it reads, [`RuleKind::CantActivateOn`], which activating one of its
    /// abilities reads, [`RuleKind::Ignored`], which the ban it is about reads,
    /// [`RuleKind::EndedFor`], which a player with priority may pay, and [`RuleKind::IgnoresShroud`],
    /// which choosing it as a target reads). "Can't be attacked" is read of the planeswalker's own
    /// abilities alone, so only a static ability makes it.
    #[inline]
    pub(super) const fn started_on_a_permanent(self) -> bool {
        matches!(
            self,
            RuleKind::CantAttack
                | RuleKind::CantBlock
                | RuleKind::StaysTapped
                | RuleKind::BlockAnyNumber
                | RuleKind::BlockAdditional
                | RuleKind::CantPhaseIn
                | RuleKind::CantPhaseOut
                | RuleKind::CantUntap
                | RuleKind::CantBeRegenerated
                | RuleKind::DamageStaysOn
                | RuleKind::PermanentCantGetAnyCounters
                | RuleKind::CantActivateOn
                | RuleKind::ActivatesLoyaltyTwice
                | RuleKind::CantBeTargeted
                | RuleKind::Ignored
                | RuleKind::EndedFor
                | RuleKind::IgnoresShroud
                | RuleKind::AttackingDoesntTap
        ) || (self.is_combat()
            && !self.of_players()
            && !matches!(
                self,
                RuleKind::CantBeAttacked
                    | RuleKind::AttackersLimited
                    | RuleKind::AttacksHostsController
                    | RuleKind::MustAttackYouOrPlaneswalkers
                    | RuleKind::AllAttackIfAnyDoes
                    | RuleKind::PlayerAttackersLimited
                    | RuleKind::AttackCostPart
                    | RuleKind::AttacksIfOthersAttack
                    | RuleKind::AllAttackIfThisDoes
                    | RuleKind::ReachAgainst
                    | RuleKind::BlocksShadow
                    | RuleKind::BlockThoughTapped
                    | RuleKind::BlocksDespiteLandwalk
                    | RuleKind::LandwalkIgnored
                    | RuleKind::BlockCostAgainst
            ))
    }

    /// Whether a change of this kind reads the permanent that makes it: a value it chose as it
    /// entered, its controller, for whom a filter is read, or the permanent it is attached
    /// to. So only a static ability may make it. "Players can't search libraries" reads its permanent
    /// for the players who ignore it alone, so a resolved effect may start that one too.
    #[inline]
    pub(super) const fn reads_its_maker(self) -> bool {
        matches!(
            self,
            RuleKind::CantActivateNamed
                | RuleKind::CantActivateFiltered
                | RuleKind::CantActivateMana
                | RuleKind::CantActivateNamedMana
                | RuleKind::CantActivateExceptLoyalty
                | RuleKind::CantActivateWithTap
                | RuleKind::CantCastNamed
                | RuleKind::AbilityCost
                | RuleKind::AbilityCostPart
                | RuleKind::UnlockCost
                | RuleKind::MorphCost
                | RuleKind::LifeForLess
                | RuleKind::ManaAbilitiesCostLife
                | RuleKind::AttacksHostsController
                | RuleKind::MustAttackYouOrPlaneswalkers
                | RuleKind::AllAttackIfAnyDoes
                | RuleKind::PlayerAttackersLimited
                | RuleKind::LoyaltyCost
                | RuleKind::ExtraVotes
                | RuleKind::MustTarget
                | RuleKind::ExtraDevotion
                | RuleKind::CantBeTargeted
                | RuleKind::CantBeEnchanted
                | RuleKind::CantGainControl
                | RuleKind::CantSearchLibraries
                | RuleKind::ControlSearchAndExileFound
                | RuleKind::ReachAgainst
                | RuleKind::BlocksShadow
                | RuleKind::BlockThoughTapped
                | RuleKind::BlocksDespiteLandwalk
                | RuleKind::LandwalkIgnored
                | RuleKind::BlockCostAgainst
        )
    }
}
