//! The templates of a change to a rule of the game ([`RuleChange`]) and of a restriction on
//! the mana a mana ability makes ([`ManaRestriction`]).

pub(super) mod again;
mod attacking;
mod bans;
mod cast_from;
mod clauses;
pub(in crate::render) mod combat;
pub(in crate::render) mod costs;
mod equip;
mod exiled;
mod grants;
mod joined;
mod library_and_graveyard;
mod life_once;
mod limits;
mod mana_spending;
use limits::{morph_cost, unlock_costs};
mod objects;
mod opposing;
mod parity;
mod permanents;
pub(in crate::render) mod requirements;
mod spend;
pub(in crate::render) mod steps;
mod untap;

use super::Ctx;
use super::filters::Kind;
use super::words::capitalized;
use crate::continuous::{Governed, RuleChange, When};
use crate::effect::{Objects, Players};
use crate::filter::Filter;
use crate::ids::ZoneSet;
use clauses::{abilities_of, cast_named, play_lands_named, zone_list};

impl Ctx {
    /// A change to a rule of the game, such as "each opponent can cast spells only any time
    /// they could cast a sorcery" or "you may cast sorcery spells as though they had flash"
    /// ([CR 613.11](https://yawgatog.com/resources/magic-rules/#R61311)).
    pub(super) fn rule_change(&mut self, rule: &RuleChange) -> String {
        if let Some(text) = self.parity_restriction(rule) {
            return text;
        }
        let who = self.player(rule.players);
        let they = if rule.players == Players::You {
            "you"
        } else {
            "they"
        };
        let what = match rule.what {
            Governed::VentureCap(limit) => return super::designations::venture_cap(&who, limit),
            Governed::MoreSpellsThisTurn(more) => return clauses::only_more_spells(&who, more),
            Governed::SpellCap { spells, limit } => return self.spell_cap(&who, spells, limit),
            Governed::CastSpells(Filter::AnyOf([first, second]))
                if rule.when == When::AsInstant
                    && matches!(first, Filter::SubtypeWord(_))
                    && matches!(second, Filter::Types(_)) =>
            {
                let first = self.noun(*first, Kind::Spell).plural(Kind::Spell);
                let second = self.noun(*second, Kind::Spell).plural(Kind::Spell);
                format!("cast {first} and {second}")
            }
            Governed::CastSpells(filter) => {
                if filter.is_mana_value_of_that_spell() {
                    "cast spells with the same mana value as that spell".to_owned()
                } else {
                    let spells = self.noun(filter, Kind::Spell).plural(Kind::Spell);
                    // "Players can't cast spells during combat."
                    if rule.players == Players::EachPlayer
                        && rule.when == When::Never
                        && filter == Filter::Any
                    {
                        return format!("players can't cast {spells}");
                    }
                    if rule.players == Players::EachPlayer
                        && rule.when == When::Never
                        && filter.has_cast_mana_value_limit()
                    {
                        return format!("{spells} can't be cast");
                    }
                    format!("cast {spells}")
                }
            }
            Governed::CastFromZone { zones, spells } => {
                let spells = self.noun(spells, Kind::Spell).plural(Kind::Spell);
                let zones = zone_list(zones, "or");
                if rule.players == Players::EachPlayer {
                    return format!("players can't cast {spells} from {zones}");
                }
                format!("cast {spells} from {zones}")
            }
            // "Other players can't play lands or cast spells from their graveyards."
            Governed::PlayFromZone { zones }
                if zones == ZoneSet::GRAVEYARD
                    && (rule.players, rule.when) == (Players::EachOpponent, When::Never) =>
            {
                return "other players can't play lands or cast spells from their graveyards"
                    .to_owned();
            }
            Governed::PlayFromZone { zones } => {
                let whose = if rule.players == Players::You {
                    "your"
                } else {
                    "their"
                };
                let from = if zones == ZoneSet::HAND {
                    format!("{whose} hand")
                } else {
                    zone_list(zones, "or")
                };
                if rule.players == Players::EachPlayer {
                    return format!("players can't play cards from {from}");
                }
                format!("play cards from {from}")
            }
            // The type alone: "lands can't enter the battlefield", never "land cards".
            Governed::Enter(objects) => {
                let kind = Kind::Permanent;
                let objects = self.noun(objects, kind).plural(kind);
                return format!("{objects} can't enter the battlefield");
            }
            Governed::EnterFromZone { objects, from } => {
                let cards = Kind::Card(None);
                let objects = self.noun(objects, cards).plural(cards);
                return format!(
                    "{objects} in {} can't enter the battlefield",
                    zone_list(from, "and")
                );
            }
            // "Loyalty abilities of Jace planeswalkers you control on any player's turn".
            Governed::ActivateLoyaltyAbilities(objects @ Objects::All { .. })
                if rule.when == When::AsInstant =>
            {
                let whose = self.group(objects);
                format!("activate loyalty abilities of {whose} on any player's turn")
            }
            Governed::ActivateLoyaltyAbilities(objects) => {
                let whose = self.whose_loyalty(objects);
                if rule.players == Players::EachPlayer && rule.when == When::Never {
                    return format!("players can't activate {whose} loyalty abilities");
                }
                format!("activate {whose} loyalty abilities")
            }
            // "This creature can't block": of the creatures, not of who declares blocks.
            Governed::Block(objects) => {
                let creatures = self.banned_creatures(objects);
                return clauses::banned(&creatures, "block", rule.when);
            }
            // "Enchanted creature can't attack or block.": of the creatures, as blocking is.
            Governed::AttackOrBlock(objects) => {
                let creatures = self.objects(objects);
                return match rule.when {
                    When::Never => format!("{creatures} can't attack or block"),
                    When::OnlyAsSorcery
                    | When::OnlyOnOwnTurn
                    | When::AsInstant
                    | When::AsUsual
                    | When::Optionally => {
                        format!("{creatures} can attack and block only at a changed time")
                    }
                };
            }
            Governed::AttackYouOrYourPlaneswalkers(_)
            | Governed::AttackYouOrYourPermanents(_)
            | Governed::AttackPlayersOrPlaneswalkers(..)
            | Governed::AttackYou(_)
            | Governed::AttackItsOwner(_)
            | Governed::AttackItsOwnerOrPlaneswalkers(_)
            | Governed::CannotRepeatDefender
            | Governed::BeAttacked(_)
            | Governed::CantAttackMatchingPlaneswalkers { .. }
            | Governed::BeAttackedWithPlaneswalkers
            | Governed::PlayerBeAttacked
            | Governed::AttackPlayer(_) => return self.attack_rule(rule, &who),
            Governed::UntapInUntapStep(_)
            | Governed::RemoveDamageInCleanup(_)
            | Governed::CantPhaseIn(_)
            | Governed::CantPhaseOut(_)
            | Governed::CantUntap(_)
            | Governed::RemoveCounters { .. }
            | Governed::BeSacrificed(_)
            | Governed::Regenerate(_)
            | Governed::PreventOrRedirectDamageTo(_)
            | Governed::BecomeSuspected(_)
            | Governed::Crew(_)
            | Governed::Transform(_)
            | Governed::UmbraArmor(_)
            | Governed::UntapOnlyChosenType(_)
            | Governed::UntapAtMost { .. }
            | Governed::TurnFaceUp(_)
            | Governed::TriggerWard(_)
            | Governed::LegendRule(_)
            | Governed::StationsWith { .. }
            | Governed::StationsWithPowerTimes { .. }
            | Governed::CrewsWith { .. } => return self.permanent_restriction(rule, &who),
            Governed::SpellXAtMost(max) => return self.x_limit(max),
            Governed::SpellXIs(amount) => {
                // "The number of artifact and/or creature cards": a card of both types counts once.
                let counted = self.amount(*amount).replacen(" and ", " and/or ", 1);
                return format!("X is {counted} as you cast this spell");
            }
            Governed::CountedAsNamedBySpell {
                counted_as,
                by_spell,
            } => {
                return format!(
                    "if this card is in a graveyard, effects from spells named {by_spell} count it \
                     as a card named {counted_as}"
                );
            }
            Governed::CantTargetWhenCasting(refused) => return self.cast_target_limit(refused),
            Governed::UntapDuringUntapStepOf { .. } | Governed::DrawDuringDrawStepOf(_) => {
                return self.in_others_steps(rule.what);
            }
            Governed::TargetGraveyardCards => return steps::no_graveyard_targets(rule.players),
            Governed::TargetWithSpellsOrActivated => {
                return steps::untargetable_but_by_triggers(rule.players, &who);
            }
            Governed::CantTargetWithAbilities(objects) => {
                return steps::untargetable_by_abilities(self, rule.players, objects);
            }
            Governed::MustTarget(objects) => {
                return steps::must_target(self, rule.players, objects);
            }
            Governed::CantSearchLibraryByOpponents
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
            | Governed::IgnoreHexproof(_)
            | Governed::IgnoreShroud(_)
            | Governed::BecomeEnchanted(_)
            | Governed::GainControl(_)
            | Governed::IgnoreOpponentHexproof
            | Governed::IgnoreOpponentHexproofFor(_) => {
                return steps::opponent_rule(self, rule.what);
            }
            Governed::TriggersAgain {
                sources,
                cause,
                spells,
                another,
            } => {
                return self.triggers_again(sources, cause, spells, another);
            }
            Governed::EnteringCausesNoTriggers(f) => return self.silent_event(f, "entering"),
            Governed::DyingCausesNoTriggers(f) => return self.silent_event(f, "dying"),
            Governed::EnteringCausesNoTriggersOf { .. } | Governed::OfPermanents { .. } => {
                return self.permanent_rule(rule.what, &who);
            }
            Governed::GetCounters(kind) => format!("get additional {} counters", kind.name()),
            Governed::GetAnyCounters | Governed::ActivateAbilitiesExceptManaAndLoyalty(_) => {
                return clauses::outright_ban(rule, &who);
            }
            Governed::CastExiledWithThis { .. }
            | Governed::PlayExiledWithThis
            | Governed::PlayOpponentLibraryTop { .. }
            | Governed::PlayExiledWithThisForLess(_)
            | Governed::PlayOneExiledWithThis
            | Governed::CastOneExiledWithThis(_)
            | Governed::PlayOwnedExiledWithThis
            | Governed::CastOncePerType(_)
            | Governed::PlayFromHandOf { .. }
            | Governed::LookAtExiledWithThis
            | Governed::CastOwnedExiledWithThis { .. }
            | Governed::PlayExiledFreeOnceOnYourTurn
            | Governed::LinkedCast(_)
            | Governed::PlayLinkedOneSpellPerTurn
            | Governed::OneForeignCastFromLinkedExile
            | Governed::LinkedPlayOnOwnTurn
            | Governed::PlayOwnExiledWithThis
            | Governed::PlayOwnExiledThisTurn => return self.exiled_permission(rule, &who),
            Governed::PlayOtherGraveyardsAsYours => return self.other_graveyards(rule, false),
            // Piracy's "you may tap lands you don't control for mana. Spend this mana only to
            // cast spells."
            Governed::TapOthersLandsForMana => {
                let they = if rule.players == Players::You {
                    "you"
                } else {
                    "they"
                };
                return format!(
                    "{who} may tap lands {they} don't control for mana. Spend this mana only to \
                     cast spells"
                );
            }
            Governed::BlockAnyNumber(who) => return self.blocks_more(who, None),
            Governed::BlockAdditional(who, more) => return self.blocks_more(who, Some(more)),
            Governed::BlockAdditionalAmount(who, more) => return self.blocks_counted(who, *more),
            // "This creature can't attack": of the creatures, not of who declares attacks.
            Governed::Attack(attackers) => {
                return self.attack_restriction(rule.players, attackers, rule.when);
            }
            Governed::ActivateAbilities {
                sources,
                mana_abilities,
            } => return self.activation_ban(rule, sources, mana_abilities, &who),
            // "Enchanted creature's activated abilities with {T} in their costs can't be activated."
            Governed::ActivateTapAbilities(sources) => {
                let sources = self.activated_abilities_of(sources, &who);
                let sources = format!("{sources} with {{T}} in their costs");
                return abilities_of(&sources, rule.when, true);
            }
            // "Its activated abilities can't be activated", of the permanents an effect named.
            Governed::ActivateAbilitiesOf(objects) => {
                let whose = self.objects_possessive(objects);
                return abilities_of(&format!("{whose} activated abilities"), rule.when, true);
            }
            // "Spells with the chosen names can't be cast", of the names two players chose.
            Governed::CastNamed(named @ crate::Named::Chosen)
                if self.chosen_name_or_names(named) == "names" && rule.when == When::Never =>
            {
                return "spells with the chosen names can't be cast".to_owned();
            }
            Governed::CastNamed(named) => {
                let exiled = match named.permanents() {
                    Some(&permanents) => self.a_permanent(permanents),
                    None => self.exiled_namesake(),
                };
                return cast_named(named, rule, &who, &exiled);
            }
            Governed::PlayLandsNamed(named) if let Some(&permanents) = named.permanents() => {
                let nonbasic = matches!(named, crate::Named::NonbasicOfPermanent(_));
                let lands = if nonbasic { "nonbasic lands" } else { "lands" };
                return play_lands_named(&who, lands, &self.a_permanent(permanents));
            }
            Governed::PlayMatchingLands(&lands) => {
                let kind = Kind::Card(None);
                let lands = (self.noun(lands, kind).plural(kind)).replacen("cards", "lands", 1);
                if rule.players == Players::EachPlayer {
                    return format!("players can't play {lands}");
                }
                format!("play {lands}")
            }
            Governed::PlayLandsNamed(named) => {
                let name = self.chosen_name_or_names(named);
                return format!("lands with the chosen {name} can't be played");
            }
            // "This spell can't be countered": of the spells, not of who would counter them.
            Governed::Counter(objects) | Governed::CounterBy { objects, .. } => {
                return self.uncounterable(rule, objects, &who);
            }
            Governed::CounterAny => return "spells and abilities can't be countered".to_owned(),
            Governed::PreventDamageBy {
                combat_only,
                source,
            } => {
                if rule.when == When::AsUsual {
                    let damage = super::prevention::damage_kind(combat_only.then_some(true));
                    let by = self.damage_sources(source);
                    return format!("prevent all {damage} that would be dealt by {by}");
                }
                return self.unpreventable(combat_only, Some(source));
            }
            Governed::DamageSourceIsColorless(source) => {
                return self.colorless_sources_of_damage(source);
            }
            Governed::PreventDamage { combat_only } => {
                return self.unpreventable(combat_only, None);
            }
            Governed::TakeStep(_) | Governed::TakePhase(_) => return self.skipped(rule, &who),
            Governed::Player(changes) => return self.player_rules(rule.players, changes, false),
            Governed::PlayerProtection(from) => return self.player_protection(from, &who),
            Governed::SpellCosts {
                spells,
                change,
                nth,
            } => {
                return self.spell_cost_change(spells, change, nth, rule.players, &who);
            }
            Governed::AbilityCosts(cost) => return self.ability_cost_change(cost, None, &who),
            Governed::AbilityCostsBy { cost, less } => {
                return self.ability_cost_change(cost, Some(*less), &who);
            }
            Governed::AbilityCostPart { cost, part } => {
                let abilities = self.activated_abilities_of(cost.sources, &who);
                let part = capitalized(&self.cost_part(*part).unwrap_or_default());
                return if let Some(color) = cost.per_symbol() {
                    let color = crate::naming::mana_color(color);
                    format!(
                        "activated abilities cost an additional \"{part}\" to activate for each {color} mana symbol in their activation costs"
                    )
                } else {
                    format!("{abilities} cost an additional \"{part}\" to activate")
                };
            }
            Governed::UnlockCosts(change) => return unlock_costs(rule.players, &who, change),
            Governed::MorphCost(cost) => return morph_cost(rule.players, &who, cost),
            Governed::MaximumHandSize(size) => return self.hand_size(rule.players, size),
            Governed::SearchLibraries
            | Governed::ControlSearchAndExileFound
            | Governed::Ignored
            | Governed::EndedFor(_) => return steps::search_ban(rule, &who),
            // "Creatures in each sector can be blocked only by creatures in the same sector."
            Governed::BlockSameSector => return super::sectors::same_sector_blocks(""),
            // "Attacking doesn't cause creatures you control to tap", and `again` adds the rest.
            Governed::AttackingDoesntTap { creatures, .. } => {
                return format!("attacking doesn't cause {} to tap", self.group(creatures));
            }
            // "Players can't cycle cards."
            Governed::CycleCards => {
                if rule.players == Players::EachPlayer {
                    return "players can't cycle cards".to_owned();
                }
                "cycle cards".to_owned()
            }
            // "You may pay {0} rather than pay the echo cost for permanents you control."
            Governed::EchoCostZero => {
                return format!(
                    "{who} may pay {{0}} rather than pay the echo cost for permanents {who} control"
                );
            }
            // "While voting, you may vote an additional time."
            Governed::MayVoteAgain => {
                return format!("while voting, {who} may vote an additional time");
            }
            // "While voting, you get an additional vote."
            Governed::VotesAgain => {
                return format!("while voting, {who} get an additional vote");
            }
            // "You choose how each player votes this turn.", whose duration the effect adds.
            Governed::ChooseVotes => return format!("{who} choose how each player votes"),
            Governed::LandDuringCascade => return super::bring::land_during_cascade(&who),
            // "You can't play lands."
            Governed::PlayLands => {
                if rule.players == Players::EachPlayer {
                    return "players can't play lands".to_owned();
                }
                "play lands".to_owned()
            }
            Governed::ExtraLandPlays(_)
            | Governed::PayLifeFromLibrary
            | Governed::PlayLandsFrom(_)
            | Governed::PlayMatchingLandsFrom { .. }
            | Governed::CastFromLibraryTop { .. }
            | Governed::CastFromLibraryTopOnceEachTurn { .. }
            | Governed::PlayFromLibraryTopOnceEachTurn { .. }
            | Governed::CastFromLibraryTopWithHaste(_)
            | Governed::CastFromLibraryTopWithParts { .. }
            | Governed::CastTopWithCounter { .. }
            | Governed::PlotFromLibraryTop
            | Governed::CastFromGraveyard { .. }
            | Governed::CastOnceFromGraveyard { .. }
            | Governed::CastFromOwnGraveyardExiling(_)
            | Governed::CastTopOfOwnGraveyardExiling(_)
            | Governed::CastFromGraveyardForLife(_)
            | Governed::CastFromAnyGraveyard { .. }
            | Governed::CastOnceFromGraveyardOf { .. } => {
                return self.library_or_graveyard_permission(rule, &who);
            }
            Governed::AlternativeCost { .. }
            | Governed::PayManaValueInstead(_)
            | Governed::KeyedCost { .. }
            | Governed::GraveyardKeyed { .. }
            | Governed::GrantWarp { .. }
            | Governed::GrantEvoke { .. }
            | Governed::GrantOffspring { .. }
            | Governed::GrantStickerKicker { .. }
            | Governed::GrantBlitzAtManaCost(_)
            | Governed::CastFreeOnceEachTurn { .. }
            | Governed::LifeForManaValueOnce { .. }
            | Governed::CollectEvidenceInstead { .. }
            | Governed::GrantPayment { .. }
            | Governed::GrantCastAbility { .. }
            | Governed::GrantFirstCastAbility { .. }
            | Governed::GrantFirstCastKeyword { .. }
            | Governed::GrantEmerge { .. }
            | Governed::GrantMadness(_)
            | Governed::GrantRebound(_)
            | Governed::GrantSplitSecond(_)
            | Governed::GrantConspire(_)
            | Governed::GrantConspireFrom { .. }
            | Governed::GrantCasualty { .. }
            | Governed::GrantReplicateCost { .. }
            | Governed::PayMoreForCounters { .. }
            | Governed::GrantReplicate(_) => return self.granted_to_spells(rule, &who),
            Governed::LifeForMana(_)
            | Governed::PayLifeForMana { .. }
            | Governed::LifeForLess { .. }
            | Governed::PayLifeToCastOrActivate
            | Governed::ForbidManaLifeAndNonlandSacrifice
            | Governed::ForbidLifeAndCreatureSacrifice
            | Governed::ManaAbilitiesCostLife { .. } => return self.life_rule(rule, &who),
            Governed::LoyaltyCosts(_)
            | Governed::ExtraLoyaltyActivations(_)
            | Governed::ExtraPowerUpActivations(_)
            | Governed::ExtraDevotion(_) => {
                return super::paid::numeric_rule(rule.what, &who);
            }
            Governed::SpendAnyTypeToCast(_)
            | Governed::SpendAnyTypeForOneSpell
            | Governed::SpendAsAnyColorForAnything
            | Governed::SpendOnlyAs { .. }
            | Governed::SpendColorAsColor { .. }
            | Governed::SpendAsAnyColorToCast(_)
            | Governed::PlayFromExile { .. }
            | Governed::CastFromExile { .. }
            | Governed::PlayFromExileOnceEachTurn { .. }
            | Governed::PlayFromYourExile { .. }
            | Governed::SpendAsAnyColor(_)
            | Governed::SpendAnyTypeToActivate(_)
            | Governed::SpendColorAsAnyColor(..) => return self.mana_spending_rule(rule, &who),
            Governed::Equip(rule) => return equip::says(rule, &who),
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
            | Governed::ChooseAttackers(_) => {
                // A static requirement says when it holds, as "attacks each combat if able" does.
                let who = if matches!(rule.players, Players::NotedInDraft(_)) {
                    format!("{who} each combat")
                } else {
                    who
                };
                return self.combat_rule(rule.what, &who);
            }
        };
        match (rule.when, rule.what) {
            (When::Never, _) => format!("{who} can't {what}"),
            (When::OnlyAsSorcery, _) => {
                format!("{who} can {what} only any time {they} could cast a sorcery")
            }
            // "Players can cast spells only during their own turns".
            (When::OnlyOnOwnTurn, _) => clauses::only_on_own_turn(rule.players, &who, &what),
            (When::AsInstant, Governed::ActivateLoyaltyAbilities(_)) => {
                format!("{who} may {what} any time {they} could cast an instant")
            }
            (When::AsInstant, _) => clauses::with_flash(&who, &what),
            (When::AsUsual, _) => format!("{who} {what} as usual"),
            (When::Optionally, _) => format!("{who} may choose not to {what}"),
        }
    }
}
