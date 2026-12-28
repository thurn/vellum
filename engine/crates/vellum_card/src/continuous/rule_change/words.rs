//! [`super::RuleChange::words`]'s phrases for the kinds of rule a card may change.

use super::blocked_by::blocked_by_words;
use super::player_words::player_words;
use super::shared::payment_keyword;
use super::spell_cost::cost_words;
use super::spell_words::spells;
use super::{EquipRule, Governed, HandSize, RuleChange, SpellCost, When};

/// Spells cast for an alternative cost, perhaps only the `nth` each turn or on the caster's turn.
pub(super) fn alternative_cost_words(spells: &str, nth: Option<u8>, own_turn: bool) -> String {
    let mut words = format!("casting {spells} for an alternative cost");
    if let Some(n) = nth {
        words = format!("{words}, for number {n} of them each turn");
    }
    if own_turn {
        words.push_str(", on their own turn");
    }
    words
}

/// [`RuleChange::words`] of a combat requirement, restriction or cost to attack.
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
        Governed::BlockDespiteLandwalk(_) => {
            "with creatures that can block creatures with landwalk".to_owned()
        }
        Governed::AttackDespiteDefender(_) => {
            "with creatures that can attack as though they didn't have defender".to_owned()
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
        Governed::AllAttackIfAnyDoes => {
            "whose creatures all attack if able once one attacks".to_owned()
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
        Governed::Goaded | Governed::GoadedMatching(_) => "with goaded creatures".to_owned(),
        Governed::Alone { .. } => "with creatures that can't attack or block alone".to_owned(),
        Governed::UnlessGreaterPower { .. } => {
            "with creatures that can't attack or block without greater power".to_owned()
        }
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
        Governed::AttackCost(cost) => {
            format!("attacked only by creatures whose controller pays {cost:?} for each")
        }
        Governed::AttackCostWithPlaneswalkers(cost) => format!(
            "attacked, with their planeswalkers, only by creatures whose controller pays {cost:?} \
             for each"
        ),
        Governed::AttackCostWithPlaneswalkersBy(amount) => format!(
            "attacked, with their planeswalkers, only by creatures whose controller pays \
             {amount:?} mana for each"
        ),
        Governed::AttackCostPart { .. } => {
            "with creatures that attack only if their controller pays a cost".to_owned()
        }
        Governed::BlockCost(cost) => {
            format!("with creatures that block only if their controller pays {cost:?} for each")
        }
        Governed::CombatCostOn(objects, cost) => {
            format!("with {objects:?} attacking or blocking only if their controller pays {cost:?}")
        }
        Governed::CombatCostOnBy(objects, amount) => format!(
            "with {objects:?} attacking or blocking only if their controller pays {amount:?} mana"
        ),
        Governed::ChooseBlocks(_) => "whose blocks another player chooses".to_owned(),
        Governed::ChooseAttackers(_) => "whose attackers another player chooses".to_owned(),
        Governed::CastSpells(_)
        | Governed::SpellCap { .. }
        | Governed::CastNamed(_)
        | Governed::CastFromZone { .. }
        | Governed::PlayFromZone { .. }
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
        | Governed::AttackYou(_)
        | Governed::AttackItsOwner(_)
        | Governed::ActivateAbilities { .. }
        | Governed::ActivateAbilitiesExceptManaAndLoyalty(_)
        | Governed::ActivateAbilitiesOf(_)
        | Governed::Counter(_)
        | Governed::CounterBy { .. }
        | Governed::CounterAny
        | Governed::DrawDuringDrawStepOf(_)
        | Governed::TargetGraveyardCards
        | Governed::CantSearchLibraryByOpponents
        | Governed::SearchLibraries
        | Governed::BlockSameSector
        | Governed::CycleCards
        | Governed::EchoCostZero
        | Governed::Ignored
        | Governed::CantCauseDiscardOrSacrifice
        | Governed::CantCauseSacrifice
        | Governed::CantBeTargetedByOpponents(_)
        | Governed::CantBeTargetedByOpponentsSpells { .. }
        | Governed::CantBeTargetedByOpponentsAbilities { .. }
        | Governed::CantBeTargetedBySpells { .. }
        | Governed::TargetedBySource(..)
        | Governed::CantTargetWithAbilities(_)
        | Governed::IgnoreOpponentHexproof
        | Governed::IgnoreOpponentHexproofFor(_)
        | Governed::PreventDamage { .. }
        | Governed::PreventDamageBy { .. }
        | Governed::SpellCosts { .. }
        | Governed::AbilityCosts(_)
        | Governed::AbilityCostsBy { .. }
        | Governed::UnlockCosts(_)
        | Governed::AlternativeCost { .. }
        | Governed::GrantWarp { .. }
        | Governed::CastFreeOnceEachTurn { .. }
        | Governed::CollectEvidenceInstead { .. }
        | Governed::KeyedCost { .. }
        | Governed::GrantPayment { .. }
        | Governed::LifeForMana(_)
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
        | Governed::VentureCap(_)
        | Governed::MoreSpellsThisTurn(_)
        | Governed::CastExiledWithThis { .. }
        | Governed::CastOwnedExiledWithThis { .. }
        | Governed::PlayExiledFreeOnceOnYourTurn
        | Governed::PlayLinkedOneSpellPerTurn
        | Governed::PlayExiledWithThis
        | Governed::PlayExiledWithThisForLess(_)
        | Governed::PlayOwnExiledWithThis
        | Governed::PlayOwnExiledThisTurn
        | Governed::LookAtExiledWithThis
        | Governed::CastFromLibraryTop { .. }
        | Governed::CastFromLibraryTopOnceEachTurn { .. }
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
        | Governed::CastFromOwnGraveyardExiling(_)
        | Governed::CastFromAnyGraveyard { .. }
        | Governed::PlayFromExile { .. }
        | Governed::CastFromExile { .. }
        | Governed::PlayFromExileOnceEachTurn { .. }
        | Governed::SpendAnyTypeToCast(_)
        | Governed::SpendAnyTypeToActivate(_)
        | Governed::SpendColorAsAnyColor(..)
        | Governed::Equip(_)
        | Governed::SpendAsAnyColorToCast(_)
        | Governed::SpendAsAnyColorForAnything
        | Governed::SpendAsAnyColor(_)
        | Governed::LegendRule(_)
        | Governed::RemoveDamageInCleanup(_)
        | Governed::BeSacrificed(_)
        | Governed::Regenerate(_)
        | Governed::CantPhaseIn(_)
        | Governed::CantUntap(_)
        | Governed::BecomeSuspected(_)
        | Governed::Crew(_)
        | Governed::Transform(_)
        | Governed::SpellXAtMost(_)
        | Governed::CountedAsNamedBySpell { .. }
        | Governed::CantTargetWhenCasting(_)
        | Governed::UmbraArmor(_)
        | Governed::UntapAtMost { .. }
        | Governed::UntapOnlyChosenType(_)
        | Governed::TurnFaceUp(_)
        | Governed::IgnoreHexproof(_)
        | Governed::TriggerWard(_)
        | Governed::BeAttackedWithPlaneswalkers
        | Governed::CantAttackMatchingPlaneswalkers { .. }
        | Governed::PlayerBeAttacked
        | Governed::BeAttacked(_)
        | Governed::StationsWith { .. }
        | Governed::StationsWithPowerTimes { .. }
        | Governed::CrewsWith { .. } => unreachable!("a combat rule"),
    }
}

impl RuleChange {
    /// The rule can change which X values are legal by what the spell's mana value may be.
    pub fn limits_cast_mana_value(&self) -> bool {
        self.when == When::Never
            && matches!(self.what, Governed::CastSpells(filter) if filter.has_cast_mana_value_limit())
    }

    /// The change in words, said of who it applies to, as in "player 1 casting sorceries as though
    /// they had flash", for a description of a game or a save's record of what it would lose.
    #[allow(clippy::too_many_lines)] // One arm per rule a card may change.
    pub fn words(&self) -> String {
        match (self.what, self.when) {
            (
                Governed::SpellCap {
                    spells: filter,
                    limit,
                },
                _,
            ) => {
                format!("casting at most {limit} {} each turn", spells(filter))
            }
            (Governed::MoreSpellsThisTurn(limit), _) => {
                let spells = if limit == 1 { "spell" } else { "spells" };
                format!("casting at most {limit} more {spells} this turn")
            }
            (Governed::VentureCap(1), _) => {
                "venturing into the dungeon at most once each turn".to_owned()
            }
            (Governed::VentureCap(limit), _) => {
                format!("venturing into the dungeon at most {limit} times each turn")
            }
            (Governed::CastSpells(filter), When::OnlyAsSorcery) => {
                format!(
                    "casting {} only when they could cast a sorcery",
                    spells(filter)
                )
            }
            (Governed::CastSpells(filter), When::OnlyOnOwnTurn) => {
                format!("casting {} only during their own turns", spells(filter))
            }
            (Governed::CastSpells(filter), When::AsInstant) => {
                format!("casting {} as though they had flash", spells(filter))
            }
            (Governed::ActivateLoyaltyAbilities(_), When::OnlyAsSorcery | When::OnlyOnOwnTurn) => {
                "with loyalty abilities to activate only as a sorcery".to_owned()
            }
            (Governed::ActivateLoyaltyAbilities(_), When::AsInstant) => {
                "with loyalty abilities to activate at instant speed".to_owned()
            }
            (Governed::CastSpells(filter), When::Never) => {
                format!("unable to cast {}", spells(filter))
            }
            (Governed::ActivateLoyaltyAbilities(_), When::Never) => {
                "with loyalty abilities that can't be activated".to_owned()
            }
            (Governed::UntapInUntapStep(_), When::Optionally) => {
                "with permanents they may choose not to untap during their untap step".to_owned()
            }
            (Governed::UntapInUntapStep(_), _) => {
                "with permanents that don't untap during their untap step".to_owned()
            }
            (Governed::LegendRule(_), _) => {
                "with permanents that the legend rule doesn't apply to".to_owned()
            }
            (Governed::CantPhaseIn(_), _) => "with permanents that can't phase in".to_owned(),
            (Governed::CantUntap(_), _) => "with permanents that can't untap".to_owned(),
            (Governed::BeSacrificed(_), _) => "with permanents that can't be sacrificed".to_owned(),
            (Governed::Regenerate(_), _) => "with permanents that can't be regenerated".to_owned(),
            (Governed::BecomeSuspected(_), _) => {
                "with creatures that can't become suspected".to_owned()
            }
            (Governed::Crew(_), _) => "with creatures that can't crew Vehicles".to_owned(),
            (Governed::Transform(_), _) => "with permanents that can't transform".to_owned(),
            (Governed::UmbraArmor(_), _) => "with Auras that have umbra armor".to_owned(),
            (Governed::UntapAtMost { limit, .. }, _) => {
                format!("untapping at most {limit} of some permanents during their untap step")
            }
            (Governed::UntapOnlyChosenType(_), _) => {
                "untapping only permanents of a type they choose during their untap step".to_owned()
            }
            (Governed::TurnFaceUp(_), _) => {
                "with permanents that can't be turned face up".to_owned()
            }
            (Governed::IgnoreHexproof(_), _) => {
                "with creatures whose hexproof doesn't stop them".to_owned()
            }
            (Governed::TriggerWard(_), _) => {
                "with creatures whose ward abilities don't trigger".to_owned()
            }
            (Governed::BeAttacked(_), _) => "with planeswalkers that can't be attacked".to_owned(),
            (Governed::BeAttackedWithPlaneswalkers, _) => {
                "without being attacked, nor their planeswalkers".to_owned()
            }
            (Governed::CantAttackMatchingPlaneswalkers { subtype, .. }, _) => {
                format!("without some creatures attacking their {subtype:?} planeswalkers")
            }
            (Governed::PlayerBeAttacked, _) => "without being attacked".to_owned(),
            (Governed::SpellXAtMost(_), _) => "with spells whose X is limited".to_owned(),
            (Governed::CountedAsNamedBySpell { .. }, _) => {
                "with a card that some spells count under another name".to_owned()
            }
            (Governed::CantTargetWhenCasting(_), _) => {
                "with a spell whose targets are limited as it is cast".to_owned()
            }
            (Governed::RemoveDamageInCleanup(_), _) => {
                "with permanents that keep their damage in cleanup steps".to_owned()
            }
            (Governed::StationsWith { .. }, _) => {
                "with creatures that station permanents using their toughness".to_owned()
            }
            (Governed::StationsWithPowerTimes { factor, .. }, _) => {
                format!(
                    "with creatures that station Spacecraft as though their power were {factor} times as great"
                )
            }
            (Governed::CrewsWith { by, .. }, _) => by.words(),
            (
                Governed::BlockAnyNumber(_)
                | Governed::BlockAdditional(..)
                | Governed::BlockAdditionalAmount(..),
                _,
            ) => "with creatures that can block more than one creature".to_owned(),
            (Governed::BlockThoughTapped(_), _) => {
                "with creatures that can block while tapped".to_owned()
            }
            (Governed::PayManaValueInstead(filter), _) => {
                format!("paying the mana value of {} instead", spells(filter))
            }
            (Governed::Block(_), When::Never) => "with creatures that can't block".to_owned(),
            (Governed::Block(_), When::OnlyAsSorcery | When::OnlyOnOwnTurn | When::AsInstant) => {
                "with creatures that block at a changed time".to_owned()
            }
            (Governed::Attack(_), When::Never) => {
                "with creatures that can't attack, or only some players".to_owned()
            }
            (
                Governed::AttackYouOrYourPlaneswalkers(_)
                | Governed::AttackYou(_)
                | Governed::AttackItsOwner(_),
                When::Never,
            ) => "with creatures that can't attack some players".to_owned(),
            (
                Governed::AttackYouOrYourPlaneswalkers(_)
                | Governed::AttackYou(_)
                | Governed::AttackItsOwner(_),
                When::OnlyAsSorcery | When::OnlyOnOwnTurn | When::AsInstant,
            ) => "with creatures that attack some players at a changed time".to_owned(),
            (Governed::AttackOrBlock(_), When::Never) => {
                "with creatures that can't attack or block".to_owned()
            }
            (
                Governed::AttackOrBlock(_),
                When::OnlyAsSorcery | When::OnlyOnOwnTurn | When::AsInstant,
            ) => "with creatures that attack and block at a changed time".to_owned(),
            (Governed::Attack(_), When::OnlyAsSorcery | When::OnlyOnOwnTurn | When::AsInstant) => {
                "with creatures that attack at a changed time".to_owned()
            }
            (Governed::ActivateAbilities { sources, .. }, When::Never) => {
                format!("unable to activate the abilities of {}", sources.words())
            }
            (Governed::ActivateAbilitiesExceptManaAndLoyalty(sources), _) => format!(
                "unable to activate the abilities of {} but mana and loyalty abilities",
                sources.words()
            ),
            (Governed::ActivateAbilitiesOf(_), _) => {
                "with permanents whose abilities can't be activated".to_owned()
            }
            (
                Governed::ActivateAbilities { .. },
                When::OnlyAsSorcery | When::OnlyOnOwnTurn | When::AsInstant,
            ) => "with abilities of named sources to activate at a changed time".to_owned(),
            (Governed::CastFromZone { spells: filter, .. }, _) => {
                format!("unable to cast {} from certain zones", spells(filter))
            }
            (Governed::PlayFromZone { .. }, _) => {
                "unable to play cards from certain zones".to_owned()
            }
            (Governed::EnterFromZone { .. }, _) => {
                "with cards that can't enter the battlefield from certain zones".to_owned()
            }
            (
                Governed::CastNamed(_),
                When::Never | When::OnlyAsSorcery | When::OnlyOnOwnTurn | When::AsInstant,
            ) => "restricted in casting spells with a chosen name".to_owned(),
            (Governed::Counter(_) | Governed::CounterBy { .. }, When::Never) => {
                "with a spell that can't be countered".to_owned()
            }
            (
                Governed::Counter(_) | Governed::CounterBy { .. },
                When::OnlyAsSorcery | When::OnlyOnOwnTurn | When::AsInstant,
            ) => "with a spell countered at a changed time".to_owned(),
            (
                Governed::SpellCosts {
                    spells: filter,
                    change,
                    nth,
                },
                _,
            ) => {
                let paid = cost_words(spells(filter), change);
                nth.map_or(paid.clone(), |n| {
                    format!("{paid}, for number {n} of them each turn")
                })
            }
            (Governed::AbilityCosts(cost), _)
                if matches!(cost.only, crate::CostedAbilities::FreeCycling) =>
            {
                "paying {0} rather than pay cycling costs".to_owned()
            }
            (Governed::AbilityCosts(cost), _) if cost.more > 0 => format!(
                "paying {} more to activate the abilities of {}",
                cost.more,
                cost.sources.words()
            ),
            (Governed::AbilityCosts(cost), _) => format!(
                "paying {} less to activate the abilities of {}",
                cost.less,
                cost.sources.words()
            ),
            (Governed::AbilityCostsBy { cost, .. }, _) => format!(
                "paying less to activate the abilities of {} by a count",
                cost.sources.words()
            ),
            (Governed::UnlockCosts(SpellCost::More(n)), _) => {
                format!("paying {n} more to unlock doors")
            }
            (Governed::UnlockCosts(SpellCost::Less(n)), _) => {
                format!("paying {n} less to unlock doors")
            }
            (Governed::UnlockCosts(_), _) => "paying another amount to unlock doors".to_owned(),
            (
                Governed::AlternativeCost {
                    spells: filter,
                    cost,
                    nth,
                    own_turn,
                    once_each_turn,
                    ..
                },
                _,
            ) => {
                let words = alternative_cost_words(spells(filter), nth, own_turn);
                let price = cost.map_or(String::new(), |cost| format!(" of {cost:?}"));
                let once = if once_each_turn {
                    ", once each turn"
                } else {
                    ""
                };
                format!("{words}{price}{once}")
            }
            (
                Governed::KeyedCost {
                    spells: filter,
                    keyword,
                    ..
                },
                _,
            ) => {
                let keyword = keyword.words().0.to_lowercase();
                format!("casting {} with {keyword}", spells(filter))
            }
            (
                Governed::GrantPayment {
                    spells: filter,
                    keyword,
                },
                _,
            ) => {
                let keyword = payment_keyword(keyword);
                format!("casting {} with {keyword}", spells(filter))
            }
            (Governed::LifeForMana(color), _) => {
                format!("paying 2 life for each {color:?} mana symbol in a cost")
            }
            (
                Governed::LifeForLess {
                    spells: filter,
                    color,
                },
                _,
            ) => {
                format!(
                    "paying 2 life to cast {} for less {color:?} mana",
                    spells(filter)
                )
            }
            (Governed::ForbidManaLifeAndNonlandSacrifice, _) => {
                "paying life or sacrificing nonland permanents to cast spells or activate abilities"
                    .to_owned()
            }
            (Governed::ForbidLifeAndCreatureSacrifice, _) => {
                "paying life or sacrificing creatures to cast spells or activate abilities"
                    .to_owned()
            }
            (Governed::PayLifeToCastOrActivate, _) => {
                "paying life to cast spells or activate abilities".to_owned()
            }
            (Governed::ManaAbilitiesCostLife { life, .. }, _) => {
                format!("with mana abilities that cost {life} more life")
            }
            (Governed::LoyaltyCosts(added), _) => {
                format!("with loyalty abilities that cost {added:+} more loyalty")
            }
            (Governed::MorphCost(_), _) => "with morph costs that cost more".to_owned(),
            (Governed::ExtraLoyaltyActivations(n), _) => {
                let times = if n == 1 { "time" } else { "times" };
                format!("able to activate each planeswalker they control {n} more {times}")
            }
            (Governed::ExtraPowerUpActivations(n), _) => {
                format!("with {n} more activations of each power-up ability")
            }
            (Governed::ExtraDevotion(added), _) => format!("with devotion +{added}"),
            (Governed::GrantEmerge { spells: filter }, _) => {
                format!("casting {} with emerge", spells(filter))
            }
            (Governed::GrantMadness(cards), _) => format!("casting {} with madness", spells(cards)),
            (Governed::GrantRebound(cards), _) => format!("casting {} with rebound", spells(cards)),
            (Governed::GrantSplitSecond(cards), _) => {
                format!("casting {} with split second", spells(cards))
            }
            (Governed::GrantConspire(what), _) => format!("casting {} with conspire", spells(what)),
            (Governed::PayMoreForCounters { spells: what, .. }, _) => {
                format!("paying extra mana for counters on {}", spells(what))
            }
            (
                Governed::GrantReplicate(what) | Governed::GrantReplicateCost { spells: what, .. },
                _,
            ) => {
                format!("casting {} with replicate", spells(what))
            }
            (Governed::CounterAny, _) => {
                "with spells and abilities that can't be countered".to_owned()
            }
            (Governed::PreventDamageBy { combat_only, .. }, When::AsUsual) => {
                let combat = if combat_only { "combat " } else { "" };
                format!("preventing {combat}damage from certain sources")
            }
            (Governed::PreventDamageBy { combat_only, .. }, _) => {
                let combat = if combat_only { "combat " } else { "" };
                format!("unable to prevent {combat}damage from certain sources")
            }
            (Governed::PreventDamage { combat_only }, _) => {
                let combat = if combat_only { "combat " } else { "" };
                format!("unable to prevent {combat}damage")
            }
            (Governed::GrantWarp { cards, .. }, _) => {
                format!("casting {} from their hand with warp", spells(cards))
            }
            (Governed::GraveyardKeyed { cards, .. }, _) => {
                format!(
                    "able to cast {} from their graveyard for a keyword's cost",
                    spells(cards)
                )
            }
            (Governed::CastFreeOnceEachTurn { spells: filter, .. }, _) => {
                format!(
                    "casting {} without paying, once on each of their turns",
                    spells(filter)
                )
            }
            (Governed::CollectEvidenceInstead { spells: filter, .. }, _) => {
                format!("casting {} by collecting evidence", spells(filter))
            }
            (Governed::Player(changes), _) => player_words(changes),
            (Governed::PlayerProtection(_), _) => "protection from a quality".to_owned(),
            (Governed::MaximumHandSize(HandSize::Set(n)), _) => {
                format!("with a maximum hand size of {n}")
            }
            (Governed::MaximumHandSize(HandSize::Plus(n)), _) => {
                format!("with a maximum hand size adjusted by {n:+}")
            }
            (Governed::MaximumHandSize(HandSize::SetTo(_)), _) => {
                "with a maximum hand size equal to a count".to_owned()
            }
            (Governed::MaximumHandSize(HandSize::SevenMinus(_)), _) => {
                "with a maximum hand size of seven minus a count".to_owned()
            }
            (
                what @ (Governed::MustBlock(_)
                | Governed::MustBeBlocked(_)
                | Governed::RequireBlock { .. }
                | Governed::BeBlocked(_)
                | Governed::BlockedBy { .. }
                | Governed::BlocksOnly { .. }
                | Governed::BlocksIfAble { .. }
                | Governed::ReachAgainst(..)
                | Governed::BlocksShadow(_)
                | Governed::BlockDespiteLandwalk(_)
                | Governed::AttackDespiteDefender(_)
                | Governed::AssignsCombatDamage { .. }
                | Governed::MustAttack(_)
                | Governed::BlocksAnyIfAble(_)
                | Governed::AttacksPlayerIfAble(_)
                | Governed::AttacksPermanentIfAble(..)
                | Governed::PlayersCreaturesAttackPermanentIfAble(_)
                | Governed::AttacksOthersIfAble(_)
                | Governed::MustAttackYouOrPlaneswalkers
                | Governed::AllAttackIfAnyDoes
                | Governed::GoadedMatching(_)
                | Governed::Goaded
                | Governed::Alone { .. }
                | Governed::UnlessGreaterPower { .. }
                | Governed::OnlyAttacksAlone(_)
                | Governed::CombatLimit { .. }
                | Governed::AttackCost(_)
                | Governed::AttackCostWithPlaneswalkers(_)
                | Governed::AttackCostWithPlaneswalkersBy(_)
                | Governed::AttackCostPart { .. }
                | Governed::BlockCost(_)
                | Governed::CombatCostOn(_, _)
                | Governed::CombatCostOnBy(..)
                | Governed::ChooseBlocks(_)
                | Governed::ChooseAttackers(_)),
                _,
            ) => combat_words(what),
            (Governed::TakePhase(phase), _) => format!("skipping their {phase:?} phases"),
            (Governed::TakeStep(step), When::Never) => format!("skipping their {step:?} steps"),
            (
                Governed::TakeStep(step),
                When::OnlyAsSorcery | When::OnlyOnOwnTurn | When::AsInstant,
            ) => {
                format!("taking their {step:?} steps at a changed time")
            }
            (Governed::ExtraLandPlays(n), _) => {
                format!("able to play {n} additional lands each turn")
            }
            (Governed::PlayLands, _) => "unable to play lands".to_owned(),
            (Governed::PlayLandsNamed(_), _) => {
                "unable to play lands with a chosen name".to_owned()
            }
            (Governed::PayLifeFromLibrary, _) => {
                "exiling cards from the top of their library instead of paying life".to_owned()
            }
            (Governed::PlayLandsFrom(zone), _) => format!("able to play lands from their {zone:?}"),
            (Governed::PlayMatchingLandsFrom { zone, .. }, _) => {
                format!("able to play some lands from their {zone:?}")
            }
            (
                Governed::CastFromLibraryTop {
                    spells: filter,
                    pay_life,
                },
                _,
            ) => super::exiled::library_top_words(filter, pay_life),
            (
                Governed::CastFromLibraryTopOnceEachTurn { .. }
                | Governed::CastFromLibraryTopWithParts { .. }
                | Governed::CastFromLibraryTopWithHaste(_)
                | Governed::CastTopWithCounter { .. }
                | Governed::PlotFromLibraryTop
                | Governed::PlayFromHandOf { .. }
                | Governed::PlayOpponentLibraryTop { .. },
                _,
            ) => super::exiled::from_library_words(self.what),
            (Governed::CastFromGraveyard { spells: filter, .. }, _) => {
                format!("able to cast {} from their graveyard", spells(filter))
            }
            (Governed::CastOnceFromGraveyard { spells: filter, .. }, _) => {
                format!(
                    "able to cast one of {} from their graveyard",
                    spells(filter)
                )
            }
            (Governed::CastFromOwnGraveyardExiling(filter), _) => {
                format!(
                    "able to cast {} from your graveyard and exile them instead",
                    spells(filter)
                )
            }
            (Governed::PlayOtherGraveyardsAsYours, _) => {
                "able to play cards from other players' graveyards as from their own".to_owned()
            }
            (Governed::CastFromAnyGraveyard { spells: filter, .. }, _) => {
                format!("able to cast {} from any graveyard", spells(filter))
            }
            (Governed::UntapDuringUntapStepOf { .. }, _) => {
                "with permanents that untap during other players' untap steps".to_owned()
            }
            (Governed::DrawDuringDrawStepOf(_), _) => {
                "drawing a card during other players' draw steps".to_owned()
            }
            (Governed::TargetGraveyardCards, _) => {
                "unable to target cards in graveyards".to_owned()
            }
            (Governed::CantSearchLibraryByOpponents, _) => {
                "unable to have their spells and abilities cause them to search their library"
                    .to_owned()
            }
            (Governed::SearchLibraries, _) => "unable to search libraries".to_owned(),
            (Governed::BlockSameSector, _) => {
                "able to block only creatures in the same sector".to_owned()
            }
            (Governed::CycleCards, _) => "unable to cycle cards".to_owned(),
            (Governed::EchoCostZero, _) => "able to pay {0} for echo".to_owned(),
            (Governed::Ignored, _) => "ignoring the effect of a permanent".to_owned(),
            (Governed::CantCauseDiscardOrSacrifice, _) => {
                "protected from opponents' spells and abilities causing discard or sacrifice"
                    .to_owned()
            }
            (Governed::CantCauseSacrifice, _) => {
                "protected from opponents' spells and abilities causing sacrifices".to_owned()
            }
            (Governed::CantBeTargetedByOpponents(_), _) => {
                "with objects opponents' spells and abilities can't target".to_owned()
            }
            (Governed::CantBeTargetedByOpponentsSpells { spells: filter, .. }, _) => {
                format!("with objects opponents' {} can't target", spells(filter))
            }
            (Governed::CantBeTargetedBySpells { spells: filter, .. }, _) => {
                format!("with objects {} can't target", spells(filter))
            }
            (Governed::CantBeTargetedByOpponentsAbilities { .. }, _) => {
                "with objects some abilities opponents control can't target".to_owned()
            }
            (Governed::TargetedBySource(..), _) => {
                "unable to target some objects from some sources".to_owned()
            }
            (Governed::CantTargetWithAbilities(_), _) => {
                "unable to target some objects with abilities".to_owned()
            }
            (Governed::IgnoreOpponentHexproof | Governed::IgnoreOpponentHexproofFor(_), _) => {
                "able to target opponents and their permanents as though they didn't have hexproof"
                    .to_owned()
            }
            (Governed::TriggersAgain { .. }, _) => {
                "with triggered abilities that trigger an additional time".to_owned()
            }
            (Governed::EnteringCausesNoTriggers(_), _) => "silencing entry triggers".to_owned(),
            (Governed::DyingCausesNoTriggers(_), _) => "silencing death triggers".to_owned(),
            (Governed::EnteringCausesNoTriggersOf { .. }, _) => {
                "with permanents whose entering causes some abilities not to trigger".to_owned()
            }
            (Governed::GetCounters(kind), _) => format!("unable to get {} counters", kind.name()),
            (Governed::GetAnyCounters, _) => "unable to get counters".to_owned(),
            (Governed::OfPermanents { rule, .. }, _) => rule.words(),
            (
                Governed::CastExiledWithThis { .. }
                | Governed::CastOwnedExiledWithThis { .. }
                | Governed::PlayExiledFreeOnceOnYourTurn
                | Governed::PlayLinkedOneSpellPerTurn
                | Governed::PlayExiledWithThis
                | Governed::PlayExiledWithThisForLess(_)
                | Governed::PlayOwnExiledWithThis
                | Governed::PlayOwnExiledThisTurn
                | Governed::LookAtExiledWithThis
                | Governed::PlayFromExile { .. }
                | Governed::CastFromExile { .. }
                | Governed::PlayFromExileOnceEachTurn { .. },
                _,
            ) => super::exiled::from_exile_words(self.what),
            (Governed::SpendAnyTypeToCast(filter), _) => {
                format!("spending mana of any type to cast {}", spells(filter))
            }
            (Governed::SpendAsAnyColorToCast(filter), _) => format!(
                "spending mana as though it were mana of any color to cast {}",
                spells(filter)
            ),
            (Governed::SpendAsAnyColorForAnything, _) => {
                "spending mana as though it were mana of any color".to_owned()
            }
            (Governed::SpendAsAnyColor(_), _) => {
                "spending mana as though it were mana of any color to activate some abilities"
                    .to_owned()
            }
            (Governed::SpendAnyTypeToActivate(_), _) => {
                "spending mana of any type to activate some abilities".to_owned()
            }
            (Governed::SpendColorAsAnyColor(color, _), _) => format!(
                "spending {color:?} mana as though it were mana of any color to activate some \
                 abilities"
            ),
            (Governed::Equip(EquipRule::Timing), _) => {
                "activating equip abilities at instant speed".to_owned()
            }
            (Governed::Equip(EquipRule::FirstIsFree), _) => {
                "paying {0} for the first equip ability of each of their turns".to_owned()
            }
            (Governed::Equip(EquipRule::FirstEachTurnIsFree), _) => {
                "paying {0} for the first equip ability of each turn".to_owned()
            }
            (_, When::AsUsual) => "with a rule changed in no way".to_owned(),
            (_, When::Optionally) => "with a rule they may choose not to follow".to_owned(),
        }
    }
}
