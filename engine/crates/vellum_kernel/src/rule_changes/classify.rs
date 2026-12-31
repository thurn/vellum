//! Which [`RuleKind`] each rule change a card says is ([`RuleKind::of`]).
//!
//! Implements: none. Classifies rule changes described by card definitions.

mod blocks;
mod combat;
mod counter;
mod exiled;
mod plays;
mod statuses;
mod triggers;
mod untap;

use vellum_card::{
    AbilitySources, Filter, Governed, Objects, Players, RuleChange, SpellCost, When, Zone,
};

use super::{
    RuleKind, Unchecked, of_a_permanent, of_a_spells_characteristics, of_ability_cost, of_casting,
    of_combat, of_cost, of_permanents, of_targeting,
};

/// Whether what a part added to a cost takes can be found with no resolving effect to read.
fn is_plain_sacrifice(chosen: &vellum_card::Chosen) -> bool {
    !chosen.filter.needs_a_resolution() && !chosen.filter.reads_source_power()
}

impl RuleKind {
    /// The kind of change `rule` is, or the part of it no code reads.
    pub fn of(rule: &RuleChange) -> Result<RuleKind, Unchecked> {
        let for_controller = |kind| {
            matches!(rule.players, Players::You)
                .then_some(kind)
                .ok_or(Unchecked::Players)
        };
        let supported_players = matches!(
            rule.players,
            Players::You | Players::EachOpponent | Players::EachPlayer
        );
        let for_players = |kind| supported_players.then_some(kind).ok_or(Unchecked::Players);
        // `kind` for the spells or cards that a filter accepts by their own characteristics.
        let of_spells = |spells, kind| {
            of_a_spells_characteristics(spells)
                .then_some(kind)
                .ok_or(Unchecked::Filter)?
        };
        match (rule.what, rule.when) {
            (Governed::CastFromZone { zones, spells }, When::Never) if !zones.is_empty() => {
                of_spells(spells, for_players(RuleKind::CantCastFromZone))
            }
            // To play a card is to play it as a land or cast it as a spell (see CR 701.18b). Casts
            // are stopped as those of `CastFromZone` are, and land plays ask for this by itself.
            (Governed::PlayFromZone { zones }, When::Never) if !zones.is_empty() => {
                for_players(RuleKind::CantCastFromZone)
            }
            (Governed::Enter(_), When::Never) => for_players(RuleKind::CantEnterFromZone),
            (Governed::EnterFromZone { from, .. }, When::Never) if !from.is_empty() => {
                for_players(RuleKind::CantEnterFromZone)
            }
            (Governed::SpellCap { spells, .. }, When::Never) => {
                super::spell_cap::of_spell_cap(rule.players, spells)
            }
            // The mark for your next spell of a kind, which permits nothing
            // ([`vellum_card::NextSpellFlash`], [`vellum_card::effect::storm_spells`]).
            (Governed::CastSpells(filter), When::AsUsual) if rule.players == Players::You => {
                if of_a_spells_characteristics(filter) {
                    Ok(RuleKind::CastMarked)
                } else {
                    Err(Unchecked::Filter)
                }
            }
            (Governed::CastSpells(filter), when) => of_casting(
                filter,
                when,
                super::combat::cast_spells_players_allowed(rule.players, when, supported_players),
            ),
            // Each permanent remembers its own use, so once each turn is for "you".
            (
                Governed::AlternativeCost {
                    once_each_turn: true,
                    ..
                }
                | Governed::CastFreeOnceEachTurn { .. }
                | Governed::LifeForManaValueOnce { .. },
                _,
            ) if !matches!(rule.players, Players::You) => Err(Unchecked::Players),
            // A resolving effect may say it of the player an event named: "spells they cast this
            // turn cost {2} more to cast". A static ability of an Aura may say it of the player it
            // enchants now: "Spells enchanted player casts cost {2} more to cast" (`number_for`).
            (Governed::SpellCosts { spells, .. }, When::AsUsual)
                if matches!(
                    rule.players,
                    Players::ThatPlayer | Players::Enchanted | Players::Target(_)
                ) =>
            {
                of_cost(rule.what, spells)
            }
            // A part added to each spell is found as one added to each ability is.
            (
                Governed::SpellCosts {
                    spells,
                    change: SpellCost::PartPerSymbol(part, _),
                    nth: None,
                },
                When::AsUsual,
            ) => {
                if !part.adds_to_abilities().is_some_and(is_plain_sacrifice) {
                    return Err(Unchecked::Rule);
                }
                of_spells(spells, for_players(RuleKind::AbilityCostPart))
            }
            (
                Governed::SpellCosts { spells, .. } | Governed::AlternativeCost { spells, .. },
                When::AsUsual,
            )
            | (Governed::AlternativeCost { spells, .. }, When::AsInstant) => {
                of_cost(rule.what, spells).and_then(for_players)
            }
            (
                Governed::KeyedCost { spells, .. }
                | Governed::GrantWarp { cards: spells, .. }
                | Governed::GrantEvoke { filter: spells, .. }
                | Governed::CastFreeOnceEachTurn { spells, .. }
                | Governed::LifeForManaValueOnce { spells, .. }
                | Governed::CollectEvidenceInstead { spells, .. }
                | Governed::PayManaValueInstead(spells),
                When::AsUsual,
            ) => of_spells(spells, for_players(RuleKind::KeyedCost)),
            (Governed::GrantBlitzAtManaCost(spells), When::AsUsual) => {
                super::grants::of_blitz(spells).and_then(for_players)
            }
            (
                Governed::GrantPayment { .. }
                | Governed::GrantCastAbility { .. }
                | Governed::GrantFirstCastAbility { .. }
                | Governed::GrantFirstCastKeyword { .. },
                When::AsUsual,
            ) => super::grants::of_payment(rule.what).and_then(for_players),
            (Governed::LifeForMana(_), When::AsUsual) => for_players(RuleKind::LifeForMana),
            (Governed::PayLifeForMana { .. }, When::AsUsual) => {
                for_players(RuleKind::PayLifeForMana)
            }
            // Each permanent that says it offers it once, so it is asked of the permanents.
            (Governed::LifeForLess { spells, .. }, When::AsUsual) => {
                of_spells(spells, for_controller(RuleKind::LifeForLess))
            }
            (
                Governed::ForbidManaLifeAndNonlandSacrifice
                | Governed::ForbidLifeAndCreatureSacrifice,
                When::Never,
            ) => for_players(RuleKind::ForbidManaLifeAndNonlandSacrifice),
            (Governed::PayLifeToCastOrActivate, When::Never) => {
                for_players(RuleKind::CantPayLifeToCast)
            }
            (
                Governed::ManaAbilitiesCostLife {
                    of: Objects::This, ..
                },
                When::AsUsual,
            ) => for_controller(RuleKind::ManaAbilitiesCostLife),
            // Read of a spell on the stack alone, whose costs have been paid.
            (Governed::GrantSplitSecond(Filter::PaidWithManaFrom(_)), When::AsUsual) => {
                for_players(RuleKind::giving_keyword(&rule.what))
            }
            (
                Governed::GrantEmerge { spells: cards }
                | Governed::GrantMadness(cards)
                | Governed::GrantRebound(cards)
                | Governed::GrantSplitSecond(cards)
                | Governed::GrantConspire(cards)
                | Governed::GrantConspireFrom { spells: cards, .. }
                | Governed::GrantCasualty { spells: cards, .. }
                | Governed::GrantOffspring { spells: cards, .. }
                | Governed::GrantStickerKicker { spells: cards, .. }
                | Governed::PayMoreForCounters { spells: cards, .. }
                | Governed::GrantReplicate(cards)
                | Governed::GrantReplicateCost { spells: cards, .. },
                When::AsUsual,
            ) => {
                if !of_a_spells_characteristics(cards) {
                    return Err(Unchecked::Filter);
                }
                for_players(RuleKind::giving_keyword(&rule.what))
            }
            // Only its controller activates a permanent's abilities (see CR 606.3), so the
            // change is asked of the permanent, and is for "you" or for nobody.
            (Governed::ActivateLoyaltyAbilities(planeswalkers), When::AsInstant) => {
                super::permanents::of_loyalty_timing(planeswalkers).and_then(for_controller)
            }
            (what, When::Never) if super::bans_loyalty(what) => {
                for_players(RuleKind::CantActivateLoyalty)
            }
            // Which creatures may attack or block, how many and whom.
            (
                Governed::Block(_)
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
                | Governed::BeAttacked(_)
                | Governed::BeAttackedWithPlaneswalkers
                | Governed::CantAttackMatchingPlaneswalkers { .. }
                | Governed::PlayerBeAttacked
                | Governed::AttackPlayer(_),
                _,
            ) => combat::of(rule),
            // What may happen to a permanent, and how it stations and crews.
            (
                Governed::RemoveDamageInCleanup(_)
                | Governed::CantPhaseIn(_)
                | Governed::CantPhaseOut(_)
                | Governed::Regenerate(_)
                | Governed::PreventOrRedirectDamageTo(_)
                | Governed::BecomeSuspected(_)
                | Governed::Crew(_)
                | Governed::Transform(_)
                | Governed::BeSacrificed(_)
                | Governed::UmbraArmor(_)
                | Governed::TurnFaceUp(_)
                | Governed::BecomeEnchanted(_)
                | Governed::LegendRule(_)
                | Governed::StationsWith { .. }
                | Governed::StationsWithPowerTimes { .. }
                | Governed::CrewsWith { .. },
                _,
            ) => statuses::of(rule),
            // Which permanents untap in an untap step.
            (
                Governed::UntapInUntapStep(_)
                | Governed::UntapAtMost { .. }
                | Governed::UntapOnlyChosenType(_)
                | Governed::CantUntap(_),
                _,
            ) => untap::of(rule),
            // "Other players can't gain control of them": asked as each would gain control.
            (Governed::GainControl(_), When::Never) => {
                super::permanents::of_a_ban(rule.what).and_then(for_players)
            }
            (Governed::IgnoreShroud(_), _) => super::targeting::of_shroud(rule),
            // "Untap this artifact during each other player's untap step": of the permanent itself
            // or of the permanents a filter accepts, read for its controller.
            (
                Governed::UntapDuringUntapStepOf {
                    objects:
                        Objects::This
                        | Objects::All {
                            zone: Zone::Battlefield,
                            ..
                        },
                    players: Players::EachOpponent,
                },
                When::AsUsual,
            ) => for_controller(RuleKind::UntapsInOthersStep),
            // "You draw a card during each opponent's draw step."
            (Governed::DrawDuringDrawStepOf(Players::EachOpponent), When::AsUsual) => {
                for_controller(RuleKind::DrawsInOthersStep)
            }
            // "Cards in graveyards can't be the targets of spells or abilities."
            (Governed::TargetGraveyardCards, When::Never) => {
                for_players(RuleKind::CantTargetGraveyardCards)
            }
            (Governed::TargetWithSpellsOrActivated, When::Never) => {
                for_players(RuleKind::CantTargetWithSpellsOrActivated)
            }
            (Governed::TapOthersLandsForMana, When::AsUsual) => {
                for_players(RuleKind::TapsOthersLands)
            }
            // Which events cause triggered abilities to trigger again, or not at all.
            (
                what @ (Governed::TriggersAgain { .. }
                | Governed::EnteringCausesNoTriggers(_)
                | Governed::DyingCausesNoTriggers(_)
                | Governed::EnteringCausesNoTriggersOf { .. }),
                When::AsUsual,
            ) => triggers::kind(what).and_then(for_controller),
            (Governed::OfPermanents { permanents, rule }, When::AsUsual) => {
                of_permanents(permanents, rule).and_then(for_controller)
            }
            (Governed::RemoveCounters { on, .. }, When::Never) => {
                super::permanents::remove_counters(on).and_then(for_controller)
            }
            // A resolving effect may say it of the player it targets.
            (Governed::GetCounters(_) | Governed::GetAnyCounters, When::Never) => {
                if matches!(rule.players, Players::Target(_)) {
                    return Ok(RuleKind::CantGetCounters);
                }
                for_players(RuleKind::CantGetCounters)
            }
            (Governed::MoreSpellsThisTurn(_), When::Never) => for_controller(RuleKind::SpellCap),
            (Governed::VentureCap(_), When::Never) => for_players(RuleKind::VentureCap),
            (
                what @ (Governed::CastExiledWithThis { .. }
                | Governed::PlayExiledFreeOnceOnYourTurn
                | Governed::PlayLinkedOneSpellPerTurn
                | Governed::PlayExiledWithThis
                | Governed::LinkedCast(_)
                | Governed::PlayExiledWithThisForLess(_)
                | Governed::PlayOneExiledWithThis
                | Governed::CastOneExiledWithThis(_)
                | Governed::PlayOwnedExiledWithThis
                | Governed::CastOncePerType(_)
                | Governed::LookAtExiledWithThis
                | Governed::CastOwnedExiledWithThis { .. }
                | Governed::PlayFromExile { .. }
                | Governed::CastFromExile { .. }
                | Governed::PlayFromExileOnceEachTurn { .. }
                | Governed::PlayFromYourExile { .. }),
                When::AsUsual,
            ) => exiled::kind(what).and_then(for_controller),
            // Asked of each player it applies to, of the cards that player exiled or doesn't own.
            (
                Governed::PlayOwnExiledWithThis
                | Governed::PlayOwnExiledThisTurn
                | Governed::OneForeignCastFromLinkedExile
                | Governed::LinkedPlayOnOwnTurn,
                When::AsUsual,
            ) => for_players(RuleKind::CastExiledWithThis),
            // "Only during their own turns" is a ban that the rules lift for the active player.
            (
                Governed::ActivateAbilities {
                    sources,
                    mana_abilities,
                },
                When::Never,
            )
            | (
                Governed::ActivateAbilities {
                    sources: sources @ AbilitySources::Any,
                    mana_abilities: mana_abilities @ true,
                },
                When::OnlyOnOwnTurn,
            ) => {
                super::activation::of_ban(rule.players, supported_players, sources, mana_abilities)
            }
            // "Enchanted player can't activate abilities that aren't mana or loyalty abilities."
            (Governed::ActivateAbilitiesExceptManaAndLoyalty(AbilitySources::Any), When::Never)
                if supported_players || rule.players == Players::Enchanted =>
            {
                Ok(RuleKind::CantActivateExceptLoyalty)
            }
            (Governed::ActivateTapAbilities(sources), When::Never) => {
                super::activation::of_tap_ban(rule.players, sources)
            }
            // "Its activated abilities can't be activated for as long as it remains tapped": asked of
            // the permanent a resolving effect named, whoever would activate them.
            (Governed::ActivateAbilitiesOf(_), When::Never) => {
                if matches!(rule.players, Players::EachPlayer) {
                    Ok(RuleKind::CantActivateOn)
                } else {
                    Err(Unchecked::Players)
                }
            }
            (Governed::AbilityCosts(cost) | Governed::AbilityCostsBy { cost, .. }, when) => {
                of_ability_cost(cost, when).and_then(for_players)
            }
            (Governed::AbilityCostPart { cost, part }, When::AsUsual)
                if part.adds_to_abilities().is_some_and(is_plain_sacrifice) =>
            {
                of_ability_cost(cost, When::AsUsual)?;
                for_players(RuleKind::AbilityCostPart)
            }
            (Governed::UnlockCosts(SpellCost::Less(_) | SpellCost::More(_)), When::AsUsual) => {
                for_players(RuleKind::UnlockCost)
            }
            (Governed::MorphCost(_), When::AsUsual) => for_players(RuleKind::MorphCost),
            // "That creature's owner can't cast spells with the same name as that creature": of the
            // owner that the resolving effect finds.
            (Governed::CastNamed(vellum_card::Named::FirstTarget), When::Never)
                if matches!(rule.players, Players::OwnerOf(Objects::Target(_))) =>
            {
                Ok(RuleKind::CantCastNamed)
            }
            // The names of permanents that a filter accepts, whatever kind of spell has them.
            (Governed::CastNamed(vellum_card::Named::NonbasicOfPermanent(_)), When::Never) => {
                Err(Unchecked::Filter)
            }
            (Governed::CastNamed(vellum_card::Named::OfPermanent(permanents)), When::Never)
                if !of_a_permanent(*permanents) =>
            {
                Err(Unchecked::Filter)
            }
            (Governed::CastNamed(_), When::Never) => for_players(RuleKind::CantCastNamed),
            // Whoever would counter it, the change is asked of the spell, and is for every
            // player or for nobody.
            (Governed::Counter(Objects::This), When::Never) => {
                if matches!(rule.players, Players::EachPlayer) {
                    Ok(RuleKind::CantBeCountered)
                } else {
                    Err(Unchecked::Players)
                }
            }
            (
                what @ (Governed::Counter(Objects::All {
                    zone: Zone::Stack, ..
                })
                | Governed::CounterBy {
                    objects:
                        Objects::All {
                            zone: Zone::Stack, ..
                        },
                    ..
                }),
                When::Never,
            ) => {
                counter::of_spells(what).and_then(|()| for_players(RuleKind::SpellsCantBeCountered))
            }
            (Governed::CounterAny, When::Never) => for_players(RuleKind::SpellsCantBeCountered),
            (Governed::PreventDamage { .. } | Governed::PreventDamageBy { .. }, When::Never)
                if matches!(rule.players, Players::EachPlayer) =>
            {
                Ok(RuleKind::CantPreventDamage)
            }
            (Governed::PreventDamageBy { .. }, When::AsUsual)
                if matches!(rule.players, Players::EachPlayer) =>
            {
                Ok(RuleKind::PreventDamageBy)
            }
            (Governed::DamageSourceIsColorless(_), When::AsUsual)
                if matches!(rule.players, Players::EachPlayer) =>
            {
                Ok(RuleKind::DamageSourceIsColorless)
            }
            // A resolving effect may also change a rule for the player it targets or the one an
            // event named: "Target player can't gain life for the rest of the game", "that
            // player can't gain life for the rest of the game".
            (Governed::Player(_), When::AsUsual)
                if supported_players
                    || matches!(
                        rule.players,
                        Players::Target(_) | Players::ThatPlayer | Players::DefendingPlayer
                    ) =>
            {
                Ok(RuleKind::Player)
            }
            (Governed::PlayerProtection(_), When::AsUsual) => for_players(RuleKind::Player),
            (Governed::LoyaltyCosts(_), When::AsUsual) => for_players(RuleKind::LoyaltyCost),
            (Governed::ExtraLoyaltyActivations(1..), When::AsUsual) => {
                for_players(RuleKind::ExtraLoyaltyActivations)
            }
            (Governed::ExtraPowerUpActivations(1..), When::AsUsual) => {
                for_players(RuleKind::ExtraPowerUpActivations)
            }
            (Governed::ExtraDevotion(_), When::AsUsual) => for_players(RuleKind::ExtraDevotion),
            // "Enchanted player can't gain life.": of the player the Aura is attached to now,
            // which only its static ability says (`number_for`).
            // So is one of the player that a permanent chose as it entered.
            (Governed::Player(_), When::AsUsual)
                if matches!(rule.players, Players::Enchanted | Players::Chosen) =>
            {
                Ok(RuleKind::Player)
            }
            (
                Governed::CantSearchLibraryByOpponents
                | Governed::CantCauseDiscardOrSacrifice
                | Governed::CantCauseSacrifice
                | Governed::ProtectTokensFromOwnTriggers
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
                | Governed::EndedFor(_),
                _,
            ) => super::targeting::of_restriction_or_ignored(rule),
            // Whoever controls the source, so it is for every player.
            (Governed::TargetedBySource(..), _) if !matches!(rule.players, Players::EachPlayer) => {
                Err(Unchecked::Players)
            }
            (Governed::TargetedBySource(..), _) => of_targeting(rule.what, rule.when),
            (Governed::CantTargetWithAbilities(objects), when) => {
                super::targeting::of_abilities(objects, when).and_then(for_players)
            }
            (Governed::MustTarget(objects), when) => {
                super::targeting::of_requirement(objects, when).and_then(for_players)
            }
            (
                Governed::IgnoreHexproof(_)
                | Governed::TriggerWard(_)
                | Governed::CantBeTargetedByOpponents(_)
                | Governed::CantBeTargetedByOpponentsSpells { .. }
                | Governed::CantBeTargetedByOpponentsAbilities { .. }
                | Governed::CantBeTargetedByAbilities { .. }
                | Governed::CantBeTargetedByOnly(..)
                | Governed::CantBeTargetedBySpells { .. }
                | Governed::IgnoreOpponentHexproof
                | Governed::IgnoreOpponentHexproofFor(_),
                _,
            ) => of_targeting(rule.what, rule.when).and_then(for_controller),
            (
                Governed::MustBlock(_)
                | Governed::MustBeBlocked(_)
                | Governed::RequireBlock { .. }
                | Governed::MustBlockBy { .. }
                | Governed::BeBlocked(_)
                | Governed::BlockedBy { .. }
                | Governed::BlocksOnly { .. }
                | Governed::BlocksIfAble { .. }
                | Governed::ReachAgainst(..)
                | Governed::BlocksShadow(_)
                | Governed::BlocksAsThoughShadow(_)
                | Governed::BlockThoughTapped(_)
                | Governed::BlockDespiteLandwalk(_)
                | Governed::BlockDespite(_)
                | Governed::AttackDespiteDefender(_)
                | Governed::AttackAsThoughHasty { .. }
                | Governed::AttackDespiteDefenderAgainst(_)
                | Governed::AssignsCombatDamage { .. }
                | Governed::MustAttack(_)
                | Governed::BlocksAnyIfAble(_)
                | Governed::AttacksPlayerIfAble(_)
                | Governed::AttacksPermanentIfAble(..)
                | Governed::PlayersCreaturesAttackPermanentIfAble(_)
                | Governed::PlayersCreaturesAttackYouIfAble
                | Governed::AttackEachOther
                | Governed::BlocksByRandomPiles
                | Governed::AttacksOthersIfAble(_)
                | Governed::MustAttackYouOrPlaneswalkers
                | Governed::AtLeastOneAttacker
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
                | Governed::AttackLimitAgainst(..)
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
                | Governed::ChooseAttackers(_),
                _,
            ) => of_combat(rule),
            (Governed::TakeStep(_) | Governed::TakePhase(_), When::Never) => {
                super::skipping::of_skip(rule, supported_players)
            }
            (
                Governed::SpendAsAnyColor(_)
                | Governed::SpendAnyTypeToActivate(_)
                | Governed::SpendColorAsAnyColor(..)
                | Governed::Equip(_)
                | Governed::SpendAnyTypeToCast(_)
                | Governed::SpendAnyTypeForOneSpell
                | Governed::SpendAsAnyColorForAnything
                | Governed::SpendOnlyAs { .. }
                | Governed::SpendColorAsColor { .. }
                | Governed::SpendAsAnyColorToCast(_)
                | Governed::MaximumHandSize(_)
                | Governed::ExtraLandPlays(_)
                | Governed::PlayLands
                | Governed::PlayLandsNamed(_)
                | Governed::PlayMatchingLands(_)
                | Governed::PayLifeFromLibrary
                | Governed::PlayLandsFrom(_)
                | Governed::PlayMatchingLandsFrom { .. }
                | Governed::CastFromLibraryTop { .. }
                | Governed::CastFromLibraryTopOnceEachTurn { .. }
                | Governed::PlayFromLibraryTopOnceEachTurn { .. }
                | Governed::CastFromLibraryTopWithParts { .. }
                | Governed::CastFromLibraryTopWithHaste(_)
                | Governed::CastTopWithCounter { .. }
                | Governed::PlotFromLibraryTop
                | Governed::PlayOpponentLibraryTop { .. }
                | Governed::PlayFromHandOf { .. }
                | Governed::PlayOtherGraveyardsAsYours
                | Governed::CastFromGraveyard { .. }
                | Governed::CastFromGraveyardForLife(_)
                | Governed::GraveyardKeyed { .. }
                | Governed::CastOnceFromGraveyard { .. }
                | Governed::CastOnceFromGraveyardOf { .. }
                | Governed::CastFromOwnGraveyardExiling(_)
                | Governed::CastTopOfOwnGraveyardExiling(_)
                | Governed::CastFromAnyGraveyard { .. },
                _,
            ) => plays::of_play(rule),
            // A change to players said with a time, other permanents' loyalty abilities, attacks
            // or blocks, a restriction to the timing the rules have already, a change to when a
            // creature attacks or blocks, mana abilities or the timing of named sources'
            // abilities, countering spells other than the one it is on, a change to what a spell
            // costs said with a change to when it is cast.
            (
                Governed::ActivateLoyaltyAbilities(_)
                | Governed::ActivateAbilities { .. }
                | Governed::ActivateAbilitiesExceptManaAndLoyalty(_)
                | Governed::ActivateTapAbilities(_)
                | Governed::ActivateAbilitiesOf(_)
                | Governed::CastNamed(_)
                | Governed::CastFromZone { .. }
                | Governed::PlayFromZone { .. }
                | Governed::Enter(_)
                | Governed::EnterFromZone { .. }
                | Governed::SpellCap { .. }
                | Governed::Counter(_)
                | Governed::CounterBy { .. }
                | Governed::SpellCosts { .. }
                | Governed::AlternativeCost { .. }
                | Governed::GrantWarp { .. }
                | Governed::GrantEvoke { .. }
                | Governed::GrantBlitzAtManaCost(_)
                | Governed::PayManaValueInstead(_)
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
                | Governed::GrantStickerKicker { .. }
                | Governed::PayMoreForCounters { .. }
                | Governed::GrantReplicate(_)
                | Governed::GrantReplicateCost { .. }
                | Governed::Player(_)
                | Governed::PlayerProtection(_)
                | Governed::LoyaltyCosts(_)
                | Governed::ExtraLoyaltyActivations(_)
                | Governed::ExtraPowerUpActivations(_)
                | Governed::ExtraDevotion(_)
                | Governed::CounterAny
                | Governed::DrawDuringDrawStepOf(_)
                | Governed::TargetGraveyardCards
                | Governed::TargetWithSpellsOrActivated
                | Governed::TapOthersLandsForMana
                | Governed::PreventDamage { .. }
                | Governed::PreventDamageBy { .. }
                | Governed::DamageSourceIsColorless(_)
                | Governed::TakeStep(_)
                | Governed::TakePhase(_)
                | Governed::UnlockCosts(_)
                | Governed::AbilityCostPart { .. }
                | Governed::MorphCost(_)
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
                | Governed::PlayFromExile { .. }
                | Governed::CastFromExile { .. }
                | Governed::PlayFromExileOnceEachTurn { .. }
                | Governed::PlayFromYourExile { .. }
                | Governed::SpellXAtMost(_)
                | Governed::SpellXIs(_)
                | Governed::CountedAsNamedBySpell { .. }
                | Governed::CantTargetWhenCasting(_)
                | Governed::GainControl(_),
                _,
            ) => Err(Unchecked::Rule),
        }
    }
}
