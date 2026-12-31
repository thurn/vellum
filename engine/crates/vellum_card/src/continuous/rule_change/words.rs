//! [`super::RuleChange::words`]'s phrases for the kinds of rule a card may change.

use super::player_words::{life_words, player_words};
use super::shared::payment_keyword;
use super::spell_cost::cost_words;
use super::spell_words::{alternative_cost_words, keyword_words, spells};
use super::{FirstKeyword, Governed, RuleChange, SpellCost, When};

mod combat;
mod payments;
use combat::combat_words;
use payments::{equip_words, hand_size_words, spending_words};

impl RuleChange {
    /// The rule can change which X values are legal by what the spell's mana value may be.
    pub fn limits_cast_mana_value(&self) -> bool {
        self.when == When::Never
            && matches!(self.what, Governed::CastSpells(filter) if filter.has_cast_mana_value_limit())
    }

    /// The change in words, said of who it applies to, as in "player 1 casting sorceries as though
    /// they had flash", for a description of a game or a save's record of what it would lose.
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
            (Governed::CantPhaseOut(_), _) => "with permanents that can't phase out".to_owned(),
            (Governed::CantUntap(_), _) => "with permanents that can't untap".to_owned(),
            (Governed::BeSacrificed(_), _) => "with permanents that can't be sacrificed".to_owned(),
            (Governed::Regenerate(_), _) => "with permanents that can't be regenerated".to_owned(),
            (Governed::PreventOrRedirectDamageTo(_), _) => {
                "with permanents whose damage can't be prevented or redirected".to_owned()
            }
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
            (Governed::IgnoreShroud(_), _) => {
                "with a permanent whose shroud doesn't stop them".to_owned()
            }
            (Governed::BecomeEnchanted(_), _) => {
                "with permanents that can't be enchanted".to_owned()
            }
            (Governed::GainControl(_), _) => "unable to gain control of some permanents".to_owned(),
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
            (Governed::AttackPlayer(_), _) => "without attacking one player".to_owned(),
            (Governed::SpellXIs(_), _) => "with spells whose X is a count".to_owned(),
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
                | Governed::AttackYouOrYourPermanents(_)
                | Governed::AttackPlayersOrPlaneswalkers(..)
                | Governed::AttackYou(_)
                | Governed::AttackItsOwner(_)
                | Governed::AttackItsOwnerOrPlaneswalkers(_)
                | Governed::CannotRepeatDefender,
                When::Never | When::OnlyAsSorcery | When::OnlyOnOwnTurn | When::AsInstant,
            ) => "with creatures that can't always attack some players".to_owned(),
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
            (Governed::ActivateTapAbilities(sources), _) => format!(
                "unable to activate the abilities with {{T}} in their costs of {}",
                sources.words()
            ),
            (Governed::ActivateAbilitiesExceptManaAndLoyalty(sources), _) => format!(
                "unable to activate the abilities of {} but mana and loyalty abilities",
                sources.words()
            ),
            (Governed::ActivateAbilitiesOf(_), _) => {
                "with permanents whose abilities can't be activated".to_owned()
            }
            (Governed::ActivateAbilities { sources, .. }, When::OnlyOnOwnTurn) => format!(
                "activating the abilities of {} only during their own turns",
                sources.words()
            ),
            (Governed::ActivateAbilities { .. }, When::OnlyAsSorcery | When::AsInstant) => {
                "with abilities of named sources to activate at a changed time".to_owned()
            }
            (Governed::CastFromZone { spells: filter, .. }, _) => {
                format!("unable to cast {} from certain zones", spells(filter))
            }
            (Governed::PlayFromZone { .. }, _) => {
                "unable to play cards from certain zones".to_owned()
            }
            (Governed::EnterFromZone { .. }, _) => {
                "with cards that can't enter the battlefield from certain zones".to_owned()
            }
            (Governed::Enter(_), _) => {
                "with permanents that can't enter the battlefield".to_owned()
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
            (Governed::AbilityCosts(cost), _) if cost.only.free_costs().is_some() => {
                let costs = cost.only.free_costs().unwrap_or_default();
                format!("paying {{0}} rather than pay {costs}")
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
            (Governed::AbilityCostPart { cost, .. }, _) => format!(
                "paying one more cost to activate the abilities of {}",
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
            (Governed::GrantCastAbility { spells: filter, .. }, _) => {
                format!("casting {} with a triggered ability", spells(filter))
            }
            (Governed::GrantFirstCastAbility { spells: filter, .. }, _) => {
                format!(
                    "casting your first {} each turn with a triggered ability",
                    spells(filter)
                )
            }
            (
                Governed::GrantFirstCastKeyword {
                    spells: filter,
                    keyword,
                },
                _,
            ) => {
                let keyword = match keyword {
                    FirstKeyword::Payment(keyword) => payment_keyword(keyword),
                    FirstKeyword::Casualty(_) => "casualty",
                    FirstKeyword::Assist => "assist",
                };
                format!(
                    "casting your first {} each turn with {keyword}",
                    spells(filter)
                )
            }
            (
                what @ (Governed::LifeForMana(_)
                | Governed::PayLifeForMana { .. }
                | Governed::LifeForLess { .. }),
                _,
            ) => life_words(what),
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
            (Governed::GrantMadness(cards), _) => format!("casting {} with madness", spells(cards)),
            (Governed::GrantRebound(cards), _) => format!("casting {} with rebound", spells(cards)),
            (Governed::GrantSplitSecond(cards), _) => {
                format!("casting {} with split second", spells(cards))
            }
            (
                Governed::GrantConspire(what) | Governed::GrantConspireFrom { spells: what, .. },
                _,
            ) => format!("casting {} with conspire", spells(what)),
            (Governed::GrantCasualty { spells: what, .. }, _) => {
                format!("casting {} with casualty", spells(what))
            }
            (Governed::PayMoreForCounters { spells: what, .. }, _) => {
                format!("paying extra mana for counters on {}", spells(what))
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
            (Governed::DamageSourceIsColorless(_), _) => {
                "with certain sources of damage colorless".to_owned()
            }
            (Governed::PreventDamage { combat_only }, _) => {
                let combat = if combat_only { "combat " } else { "" };
                format!("unable to prevent {combat}damage")
            }
            (
                what @ (Governed::GrantEmerge { .. }
                | Governed::GrantReplicate(_)
                | Governed::GrantReplicateCost { .. }
                | Governed::GrantWarp { .. }
                | Governed::GrantEvoke { .. }
                | Governed::GrantBlitzAtManaCost(_)
                | Governed::GrantOffspring { .. }
                | Governed::GrantStickerKicker { .. }),
                _,
            ) => keyword_words(what),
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
            (Governed::LifeForManaValueOnce { spells: filter, .. }, _) => {
                format!(
                    "casting {} by paying life equal to their mana value, once on each of their turns",
                    spells(filter)
                )
            }
            (Governed::CollectEvidenceInstead { spells: filter, .. }, _) => {
                format!("casting {} by collecting evidence", spells(filter))
            }
            (Governed::Player(changes), _) => player_words(changes),
            (Governed::PlayerProtection(_), _) => "protection from a quality".to_owned(),
            (Governed::MaximumHandSize(size), _) => hand_size_words(size),
            (
                what @ (Governed::MustBlock(_)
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
            (Governed::PlayMatchingLands(_), _) => "unable to play some lands".to_owned(),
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
                | Governed::PlayFromLibraryTopOnceEachTurn { .. }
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
            (Governed::CastOnceFromGraveyardOf { filter, .. }, _) => {
                format!(
                    "able to cast one of {} from that player's graveyard",
                    spells(filter)
                )
            }
            (Governed::CastFromOwnGraveyardExiling(filter), _) => {
                format!(
                    "able to cast {} from your graveyard and exile them instead",
                    spells(filter)
                )
            }
            (Governed::CastTopOfOwnGraveyardExiling(filter), _) => {
                format!(
                    "able to cast {} from the top of your graveyard and exile them instead",
                    spells(filter)
                )
            }
            (Governed::CastFromGraveyardForLife(filter), _) => {
                format!(
                    "able to cast {} from your graveyard by paying life equal to their mana value",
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
            (Governed::TargetWithSpellsOrActivated, _) => {
                "unable to target players and permanents with spells or activated abilities"
                    .to_owned()
            }
            (Governed::TapOthersLandsForMana, _) => {
                "able to tap lands other players control for mana to cast spells".to_owned()
            }
            (Governed::TargetGraveyardCards, _) => {
                "unable to target cards in graveyards".to_owned()
            }
            (Governed::CantSearchLibraryByOpponents, _) => {
                "unable to have their spells and abilities cause them to search their library"
                    .to_owned()
            }
            (Governed::SearchLibraries, _) => "unable to search libraries".to_owned(),
            (Governed::ControlSearchAndExileFound, _) => {
                "controlled while searching their libraries, exiling found cards".to_owned()
            }
            (Governed::AttackingDoesntTap { .. }, _) => {
                "with creatures that attacking doesn't cause to tap".to_owned()
            }
            (Governed::BlockSameSector, _) => {
                "able to block only creatures in the same sector".to_owned()
            }
            (Governed::CycleCards, _) => "unable to cycle cards".to_owned(),
            (Governed::MayVoteAgain, _) => "able to vote an additional time".to_owned(),
            (Governed::VotesAgain, _) => "voting an additional time".to_owned(),
            (Governed::ChooseVotes, _) => "choosing how each player votes".to_owned(),
            (Governed::EchoCostZero, _) => "able to pay {0} for echo".to_owned(),
            (Governed::LandDuringCascade, _) => "able to put a land in as they cascade".to_owned(),
            (Governed::Ignored, _) => "ignoring the effect of a permanent".to_owned(),
            (Governed::EndedFor(_), _) => "able to pay to end the effect on a permanent".to_owned(),
            (Governed::CantCauseDiscardOrSacrifice, _) => {
                "protected from opponents' spells and abilities causing discard or sacrifice"
                    .to_owned()
            }
            (Governed::CantCauseSacrifice, _) => {
                "protected from opponents' spells and abilities causing sacrifices".to_owned()
            }
            (Governed::ProtectTokensFromOwnTriggers, _) => {
                "keeping their creature tokens from their own triggered abilities".to_owned()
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
            (Governed::CantBeTargetedByAbilities { .. }, _) => {
                "with objects some abilities can't target".to_owned()
            }
            (Governed::CantBeTargetedByOnly(..), _) => {
                "with objects some spells and abilities can't target".to_owned()
            }
            (Governed::TargetedBySource(..), _) => {
                "unable to target some objects from some sources".to_owned()
            }
            (Governed::CantTargetWithAbilities(_), _) => {
                "unable to target some objects with abilities".to_owned()
            }
            (Governed::MustTarget(_), _) => "required to target some permanents".to_owned(),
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
            (Governed::RemoveCounters { kind, .. }, _) => {
                format!("unable to have {} counters removed", kind.name())
            }
            (Governed::OfPermanents { rule, .. }, _) => rule.words(),
            (
                Governed::CastExiledWithThis { .. }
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
                | Governed::PlayFromYourExile { .. },
                _,
            ) => super::exiled::from_exile_words(self.what),
            (
                what @ (Governed::SpendAnyTypeToCast(_)
                | Governed::SpendAsAnyColorToCast(_)
                | Governed::SpendAnyTypeForOneSpell
                | Governed::SpendAsAnyColorForAnything
                | Governed::SpendOnlyAs { .. }
                | Governed::SpendColorAsColor { .. }
                | Governed::SpendAsAnyColor(_)
                | Governed::SpendAnyTypeToActivate(_)
                | Governed::SpendColorAsAnyColor(..)),
                _,
            ) => spending_words(what),
            (Governed::Equip(rule), _) => equip_words(rule),
            (_, When::AsUsual) => "with a rule changed in no way".to_owned(),
            (_, When::Optionally) => "with a rule they may choose not to follow".to_owned(),
        }
    }
}
