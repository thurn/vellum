//! The neighbours of a rule change: each names another thing that it could govern.

use super::super::{Kind, Neighbours, costs, here, leak, noted, operands, targets};
use super::combat::combat_neighbours;
use super::keyed::{
    evidence_neighbours, free_once_neighbours, granted_emerge_neighbours,
    granted_payment_neighbours, keyed_cost_neighbours, life_neighbours, life_once_neighbours,
};
use super::same::bans_the_same_attackers;
use super::small::{
    filters_of, lands_from_the_other_zone, objects_of, permanent_rules, player_rule_neighbours,
    skipped_steps, triggers_again, zone_governed,
};
use super::spells::{
    ability_cost_neighbours, ability_cost_part_neighbours, ability_costs_by_neighbours,
    alternative_cost_neighbours, spell_cap_neighbours, spell_cost_neighbours,
    unlock_cost_neighbours, untap_limit_neighbours,
};
use super::{
    activation, assigns, combat, exiled, filters, graveyard, keyed, library_top, protections,
    small, spells,
};
use vellum_card::{Duration, Filter, Governed, Objects, Players, RuleChange, When, Zone};

pub(in super::super) fn rules(rule: &RuleChange) -> Vec<(Kind, String, RuleChange)> {
    rules_in(rule, false)
}

pub(super) fn rules_in(rule: &RuleChange, is_static: bool) -> Vec<(Kind, String, RuleChange)> {
    let mut out = Vec::new();
    let alternatives = if rule.players == vellum_card::Players::ThatPlayer {
        operands::alternative(rule.players, vellum_card::Players::You)
    } else {
        operands::players(rule.players)
    };
    for (name, players) in alternatives {
        if is_static && bans_the_same_attackers(rule, players) {
            continue;
        }
        out.push((
            Kind::RulePlayers,
            format!("rule players {name}"),
            RuleChange { players, ..*rule },
        ));
    }
    // A cost or player rule is read independently of the timing field.
    let when = match rule.when {
        When::OnlyAsSorcery => Some(When::AsInstant),
        When::AsInstant if matches!(rule.what, Governed::CastFromLibraryTop { .. }) => {
            Some(When::AsUsual)
        }
        When::AsInstant => Some(When::OnlyAsSorcery),
        When::Never => Some(When::AsUsual),
        When::AsUsual => None,
        // "May choose not to untap" against "doesn't untap": the choice is the difference.
        // "Only during their own turns" against "can't": whose turn it is is the difference.
        When::Optionally | When::OnlyOnOwnTurn => Some(When::Never),
    };
    if let Some(when) = when {
        out.push((
            Kind::RuleWhen,
            format!("rule when {when:?}"),
            RuleChange { when, ..*rule },
        ));
    }
    for (name, what) in governed(rule.what, is_static) {
        out.push((
            Kind::RuleGoverned,
            format!("rule governed {name}"),
            RuleChange { what, ..*rule },
        ));
    }
    noted("RuleChange", &rule.what, out.len());
    out
}

fn governed(what: Governed, is_static: bool) -> Neighbours<Governed> {
    use Governed as G;
    match what {
        G::TakeStep(step) => skipped_steps(step),
        G::TakePhase(phase) => small::skipped_phases(phase),
        G::CastFromZone { .. } | G::PlayFromZone { .. } | G::EnterFromZone { .. } => {
            zone_governed(what)
        }
        G::Enter(f) => filters_of(f, G::Enter),
        G::CastSpells(f) => filters_of(f, G::CastSpells),
        G::CastNamed(named) => {
            let mut out = vec![spells::another_named_ban(named)];
            out.extend(spells::other_permanents_named(named, G::CastNamed));
            out
        }
        G::ActivateLoyaltyAbilities(o) => objects_of(o, G::ActivateLoyaltyAbilities),
        G::ActivateAbilitiesOf(o) => objects_of(o, G::ActivateAbilitiesOf),
        G::Block(o) => {
            let mut out = vec![("attack".to_owned(), G::Attack(o))];
            out.extend(combat::banned_blocker(o, is_static));
            out
        }
        G::AttackOrBlock(o) => combat::either_ban(o),
        G::AttackYouOrYourPlaneswalkers(o) => combat::ban_on_attacking_you(o),
        G::AttackYouOrYourPermanents(o) => {
            let mut out = combat::ban_on_attacking_you(o);
            out.push((
                "attack you or planeswalkers".to_owned(),
                G::AttackYouOrYourPlaneswalkers(o),
            ));
            out
        }
        // Another set of players the effect names, and any of them.
        G::AttackPlayersOrPlaneswalkers(o, _) => vec![(
            "attack each opponent".to_owned(),
            G::AttackPlayersOrPlaneswalkers(o, Players::EachOpponent),
        )],
        G::AttackYou(o) => vec![(
            "attack you or planeswalkers".to_owned(),
            G::AttackYouOrYourPlaneswalkers(o),
        )],
        G::UnlessGreaterPower {
            attack,
            block,
            creatures,
        } => combat::alone_instead(attack, block, creatures),
        G::UnlessOthers {
            attack,
            block,
            creatures,
            others,
        } => combat::other_company((attack, block), creatures, others),
        G::UnlessAlso {
            attack,
            block,
            creatures,
            with,
        } => combat::other_partner((attack, block), creatures, with),
        G::OnlyTheseAttack(o) => vec![("block".to_owned(), G::OnlyTheseBlock(o))],
        G::OnlyTheseBlock(o) => vec![("attack".to_owned(), G::OnlyTheseAttack(o))],
        G::AttackItsOwner(o) => combat::ban_on_attacking_its_owner(o),
        G::AttackItsOwnerOrPlaneswalkers(o) => combat::ban_on_owner_and_planeswalkers(o),
        G::CannotRepeatDefender => combat::ban_on_attacking_its_owner(Objects::This),
        G::BlockAnyNumber(o) => objects_of(o, G::BlockAnyNumber),
        G::BlockThoughTapped(o) => objects_of(o, G::BlockThoughTapped),
        G::BlockAdditional(o, more) => combat::blocks_more(o, more),
        G::BlockAdditionalAmount(o, more) => combat::blocks_counted(o, more),
        G::UntapInUntapStep(o) => combat::kept_tapped(o),
        G::LegendRule(o) => objects_of(o, G::LegendRule),
        G::RemoveDamageInCleanup(o) => objects_of(o, G::RemoveDamageInCleanup),
        G::BeSacrificed(o) => objects_of(o, G::BeSacrificed),
        G::Regenerate(o) => objects_of(o, G::Regenerate),
        G::PreventOrRedirectDamageTo(o) => objects_of(o, G::PreventOrRedirectDamageTo),
        G::CantPhaseIn(o) => objects_of(o, G::CantPhaseIn),
        G::CantPhaseOut(o) => objects_of(o, G::CantPhaseOut),
        G::CantUntap(o) => objects_of(o, G::CantUntap),
        G::RemoveCounters { on, kind } => objects_of(on, |on| G::RemoveCounters { on, kind }),
        G::BecomeSuspected(_) | G::Crew(_) | G::Transform(_) => small::creature_ban(what),
        G::UntapOnlyChosenType(types) => small::fewer_types_to_untap(types),
        G::UntapAtMost { permanents, limit } => untap_limit_neighbours(permanents, limit),
        G::TurnFaceUp(o) => objects_of(o, G::TurnFaceUp),
        G::IgnoreHexproof(_) | G::TriggerWard(_) => small::hexproof_or_ward(what),
        G::BecomeEnchanted(o) => objects_of(o, G::BecomeEnchanted),
        G::GainControl(o) => objects_of(o, G::GainControl),
        // Whether or not this creature attacks, or whichever creature does.
        G::AllAttackIfThisDoes => vec![
            (
                "must attack".to_owned(),
                G::MustAttack(vellum_card::Objects::This),
            ),
            (
                "only this one attacks if others do".to_owned(),
                G::AttacksIfOthersAttack(vellum_card::Objects::This),
            ),
        ],
        G::CantBeTargetedByOpponents(o) => objects_of(o, G::CantBeTargetedByOpponents),
        G::CantBeTargetedByOpponentsSpells { objects: o, spells } => small::untargetable(o, spells),
        G::CantBeTargetedByOpponentsAbilities {
            objects: o,
            sources,
        } => small::untargetable_by_abilities(o, sources),
        // Only the opponents' abilities.
        G::CantBeTargetedByAbilities { objects, sources } => vec![(
            "opponents' abilities".to_owned(),
            G::CantBeTargetedByOpponentsAbilities {
                objects,
                sources: *sources,
            },
        )],
        G::TargetedBySource(o, sources) => small::untargetable_by_source(o, sources),
        // Anyone's spells and abilities, not only those `by` accepts.
        G::CounterBy { objects, .. } => vec![("any countering".to_owned(), G::Counter(objects))],
        // Only the opponents' spells.
        G::CantBeTargetedBySpells { objects, spells } => vec![(
            "opponents' spells".to_owned(),
            G::CantBeTargetedByOpponentsSpells { objects, spells },
        )],
        // Only the opponents' spells and abilities, whatever else they can target.
        G::CantBeTargetedByOnly(o, _) => vec![(
            "opponents' spells and abilities".to_owned(),
            G::CantBeTargetedByOpponents(o),
        )],
        G::AttackingDoesntTap {
            creatures,
            while_untapped,
        } => objects_of(creatures, |creatures| G::AttackingDoesntTap {
            creatures,
            while_untapped,
        }),
        G::CantTargetWithAbilities(o) => objects_of(o, G::CantTargetWithAbilities),
        G::MustTarget(o) => objects_of(o, G::MustTarget),
        G::BeAttacked(o) => objects_of(o, G::BeAttacked),
        G::StationsWith { creatures, by } => assigns::stationing_neighbours(creatures, by),
        G::StationsWithPowerTimes { creatures, factor } => {
            assigns::times_neighbours(creatures, factor)
        }
        G::CrewsWith { creatures, by } => assigns::crewing_neighbours(creatures, by),
        G::UntapDuringUntapStepOf { objects, players } => objects_of(objects, |objects| {
            G::UntapDuringUntapStepOf { objects, players }
        }),
        G::Counter(
            o @ Objects::All {
                filter: Filter::Any,
                ..
            },
        ) => here(
            "Objects",
            &o,
            vec![("this spell".to_owned(), Objects::This)],
        )
        .into_iter()
        .map(|(name, o)| (name, G::Counter(o)))
        .collect(),
        G::CounterAny => vec![(
            "any spell".to_owned(),
            G::Counter(Objects::All {
                zone: Zone::Stack,
                filter: Filter::Any,
            }),
        )],
        G::Counter(o @ Objects::All { .. }) => {
            let mut out = objects_of(o, G::Counter);
            out.push((
                "any spell".to_owned(),
                G::Counter(Objects::All {
                    zone: Zone::Stack,
                    filter: Filter::Any,
                }),
            ));
            out
        }
        G::Counter(o) => here(
            "Objects",
            &o,
            vec![(
                "any spell".to_owned(),
                Objects::All {
                    zone: Zone::Stack,
                    filter: Filter::Any,
                },
            )],
        )
        .into_iter()
        .map(|(name, o)| (name, G::Counter(o)))
        .collect(),
        G::Attack(attackers) => {
            let mut out = vec![("block".to_owned(), G::Block(attackers))];
            out.extend(combat::attack_objects(attackers, is_static));
            out
        }
        G::ActivateAbilities {
            sources,
            mana_abilities,
        } => activation::activate_abilities(sources, mana_abilities),
        // The same ban on loyalty abilities too, or on nothing but the abilities of permanents.
        G::ActivateAbilitiesExceptManaAndLoyalty(_) => vec![(
            "loyalty abilities too".to_owned(),
            G::ActivateAbilities {
                sources: vellum_card::AbilitySources::Matching(vellum_card::Filter::Any),
                mana_abilities: false,
            },
        )],
        // The same ban on every activated ability, or of other permanents.
        G::ActivateTapAbilities(sources) => activation::tap_abilities(sources),
        G::SpellCap { spells, limit } => spell_cap_neighbours(spells, limit),
        G::MoreSpellsThisTurn(more) => spells::more_spells_neighbours(more),
        G::VentureCap(limit) => spells::venture_cap_neighbours(limit),
        G::SpellCosts {
            spells,
            change,
            nth,
        } => spell_cost_neighbours(spells, change, nth),
        G::TriggersAgain {
            sources,
            cause,
            spells,
            another,
        } => triggers_again(sources, cause, spells, another),
        G::CastExiledWithThis { .. }
        | G::PlayExiledFreeOnceOnYourTurn
        | G::PlayLinkedOneSpellPerTurn => exiled::neighbours(what),
        G::LinkedCast(linked) => exiled::linked(linked),
        G::PlayExiledWithThis
        | G::PlayExiledWithThisForLess(_)
        | G::PlayOneExiledWithThis
        | G::CastOneExiledWithThis(_)
        | G::PlayOwnedExiledWithThis
        | G::PlayOwnExiledWithThis
        | G::PlayOwnExiledThisTurn
        | G::OneForeignCastFromLinkedExile
        | G::LinkedPlayOnOwnTurn => exiled::played_linked(what),
        G::CastOwnedExiledWithThis {
            spells,
            enters_with,
        } => exiled::owned(spells, enters_with),
        // An offer of {0} has no number, source or other kind of ability to vary.
        G::AbilityCosts(cost) if cost.only.free_costs().is_some() => Vec::new(),
        G::AbilityCosts(cost) => ability_cost_neighbours(cost),
        G::AbilityCostsBy { cost, less } => ability_costs_by_neighbours(cost, less),
        G::AbilityCostPart { cost, part } => ability_cost_part_neighbours(cost, part),
        G::UnlockCosts(change) => unlock_cost_neighbours(change),
        G::AlternativeCost { .. } => alternative_cost_neighbours(what),
        G::KeyedCost {
            spells,
            keyword,
            cost,
        } => keyed_cost_neighbours(spells, keyword, cost),
        G::GraveyardKeyed { .. } => keyed::graveyard_keyed_neighbours(what),
        G::GrantWarp { .. } | G::GrantEvoke { .. } => keyed::given_cost_neighbours(what),
        G::GrantOffspring { spells, cost } => keyed::granted_offspring_neighbours(spells, cost),
        G::GrantStickerKicker { spells, cost } => {
            keyed::granted_sticker_kicker_neighbours(spells, cost)
        }
        G::CastFreeOnceEachTurn { spells, from } => free_once_neighbours(spells, from),
        G::LifeForManaValueOnce { spells, from } => life_once_neighbours(spells, from),
        G::CollectEvidenceInstead { spells, evidence } => evidence_neighbours(spells, evidence),
        G::GrantPayment { spells, keyword } => granted_payment_neighbours(spells, keyword),
        G::GrantCastAbility { spells, grant } => {
            filters_of(spells, |spells| G::GrantCastAbility { spells, grant })
        }
        G::GrantFirstCastAbility { spells, grant } => {
            filters_of(spells, |spells| G::GrantFirstCastAbility { spells, grant })
        }
        G::GrantFirstCastKeyword { spells, keyword } => {
            keyed::first_cast_keyword_neighbours(spells, keyword)
        }
        G::SpendOnlyAs { .. }
        | G::SpendColorAsColor { .. }
        | G::LifeForMana(_)
        | G::PayLifeForMana { .. }
        | G::LifeForLess { .. }
        | G::PayLifeFromLibrary
        | G::PayLifeToCastOrActivate
        | G::ForbidManaLifeAndNonlandSacrifice
        | G::ForbidLifeAndCreatureSacrifice
        | G::ManaAbilitiesCostLife { .. } => life_neighbours(what),
        G::GrantEmerge { spells } => granted_emerge_neighbours(spells),
        G::GrantMadness(cards) => filters_of(cards, G::GrantMadness),
        G::GrantBlitzAtManaCost(spells) => filters_of(spells, G::GrantBlitzAtManaCost),
        G::PayManaValueInstead(spells) => filters_of(spells, G::PayManaValueInstead),
        G::GrantRebound(spells) => filters_of(spells, G::GrantRebound),
        G::GrantSplitSecond(spells) => filters_of(spells, G::GrantSplitSecond),
        G::GrantConspire(spells) => filters_of(spells, G::GrantConspire),
        G::GrantConspireFrom { spells, from } => keyed::zoned_conspire_neighbours(spells, from),
        G::GrantCasualty { spells, minimum } => keyed::granted_casualty_neighbours(spells, minimum),
        G::PayMoreForCounters { spells, counter } => {
            filters_of(spells, |spells| G::PayMoreForCounters { spells, counter })
        }
        G::GrantReplicate(spells) => filters_of(spells, G::GrantReplicate),
        G::GrantReplicateCost { spells, cost } => keyed::written_replicate_neighbours(spells, cost),
        G::SpellXIs(amount) => spells::defined_x_neighbours(amount),
        G::SpellXAtMost(max) => spells::x_limit_neighbours(max),
        G::CountedAsNamedBySpell { by_spell, .. } => spells::other_name_neighbours(by_spell),
        G::CantTargetWhenCasting(refused) => spells::cast_target_neighbours(refused),
        // An equip ability's rule has no other meaning.
        // Goaded: only `Effect::Goad` starts it, and its own neighbours change what it goads.
        // Counters a player can't get: a mutant of the replacement starting it changes the count.
        // Umbra armor: read only of the Aura itself, whose condition has its own.
        // Tapping lands you don't control: no other entry is near it.
        G::Equip(_)
        | G::SpendAnyTypeToActivate(_)
        | G::SpendColorAsAnyColor(..)
        | G::Goaded
        | G::UmbraArmor(_)
        | G::GetCounters(_)
        | G::GetAnyCounters
        | G::DrawDuringDrawStepOf(_)
        | G::TargetGraveyardCards
        | G::TargetWithSpellsOrActivated
        | G::CantSearchLibraryByOpponents
        | G::SearchLibraries
        | G::ControlSearchAndExileFound
        | G::BlockSameSector
        | G::CycleCards
        | G::MayVoteAgain
        | G::ChooseVotes
        | G::EchoCostZero
        | G::LandDuringCascade
        | G::MorphCost(_)
        | G::Ignored
        | G::EndedFor(_)
        | G::SpendAnyTypeForOneSpell
        | G::SpendAsAnyColorForAnything
        | G::CantCauseDiscardOrSacrifice
        | G::CantCauseSacrifice
        | G::ProtectTokensFromOwnTriggers
        | G::IgnoreOpponentHexproof
        | G::MustAttackYouOrPlaneswalkers
        | G::AtLeastOneAttacker
        | G::AllAttackIfAnyDoes
        | G::IgnoreShroud(_)
        | G::AttacksIfOthersAttack(_)
        | G::BeAttackedWithPlaneswalkers
        | G::LookAtExiledWithThis
        | G::CastOncePerType(_)
        | G::TapOthersLandsForMana => Vec::new(),
        // Creatures of other kinds, or every creature.
        G::AllAttackIfAnyMatchingDoes(filter) => {
            targets::filters_in(filter, targets::Scope::Battlefield)
                .into_iter()
                .map(|(name, filter)| (name, G::AllAttackIfAnyMatchingDoes(filter)))
                .chain([(
                    "every creature".to_owned(),
                    G::AllAttackIfAnyMatchingDoes(vellum_card::Filter::Types(
                        vellum_card::Types::CREATURE,
                    )),
                )])
                .collect()
        }
        G::PreventDamageBy {
            combat_only,
            source,
        } => combat::prevention(combat_only, Some(source)),
        G::DamageSourceIsColorless(source) => (super::filters(source).into_iter())
            .map(|(name, source)| (name, G::DamageSourceIsColorless(source)))
            .collect(),
        G::PreventDamage { combat_only } => combat::prevention(combat_only, None),
        G::AttacksPlayerIfAble(objects) => operands::objects_matching(objects, &|o| {
            super::super::effects::accepted(vellum_card::Effect::ChangeRule {
                rule: leak(RuleChange {
                    players: vellum_card::Players::EachOpponent,
                    what: G::AttacksPlayerIfAble(o),
                    when: When::AsUsual,
                }),
                duration: Duration::EndOfTurn,
            })
        })
        .into_iter()
        .map(|(name, o)| (name, G::AttacksPlayerIfAble(o)))
        .collect(),
        // A ban on lands from graveyards alone, so that a land in hand may be played.
        G::PlayLands => {
            let zone = Zone::Graveyard;
            vec![("from graveyards alone".to_owned(), G::PlayLandsFrom(zone))]
        }
        G::PlayLandsNamed(named) => {
            let mut out = vec![("every land".to_owned(), G::PlayLands)];
            out.extend(spells::other_permanents_named(named, G::PlayLandsNamed));
            out
        }
        G::PlayMatchingLands(_) => vec![("every land".to_owned(), G::PlayLands)],
        G::PlayLandsFrom(zone) => lands_from_the_other_zone(zone),
        G::PlayMatchingLandsFrom { zone, lands } => small::matching_lands(zone, lands),
        G::CastFromLibraryTop { spells, pay_life } => {
            library_top::neighbours(filters(spells), spells, pay_life)
        }
        G::CastFromLibraryTopOnceEachTurn { spells } => {
            library_top::once_each_turn(filters(spells), spells)
        }
        G::PlayFromLibraryTopOnceEachTurn { cards } => {
            library_top::play_once_each_turn(filters(cards), cards)
        }
        G::CastFromLibraryTopWithHaste(spells) => library_top::with_haste(filters(spells), spells),
        G::CastFromLibraryTopWithParts { spells, parts } => {
            library_top::with_parts(filters(spells), spells, parts)
        }
        G::CastTopWithCounter { spells, .. } => library_top::with_counter(filters(spells), what),
        G::PlotFromLibraryTop | G::PlayOpponentLibraryTop { .. } | G::PlayFromHandOf { .. } => {
            library_top::others(what)
        }
        G::PlayOtherGraveyardsAsYours | G::CastFromGraveyard { .. } => graveyard::neighbours(what),
        G::CastOnceFromGraveyard {
            spells,
            enters_with,
            changed,
        } => graveyard::once(spells, enters_with, changed),
        G::CastOnceFromGraveyardOf { player, filter } => graveyard::once_of(player, filter),
        G::CastFromOwnGraveyardExiling(spells) => graveyard::own_exiling(spells),
        G::CastTopOfOwnGraveyardExiling(spells) => graveyard::top_exiling(spells),
        G::CastFromGraveyardForLife(spells) => graveyard::for_life(spells),
        G::CastFromAnyGraveyard {
            spells,
            exiled_instead,
        } => graveyard::any_graveyard(spells, exiled_instead),
        G::Player(changes) => player_rule_neighbours(changes),
        G::PlayerProtection(from) => protections::of_player(from),
        G::LoyaltyCosts(added) => small::loyalty_costs(added),
        G::ExtraDevotion(added) => small::extra_devotion(added),
        G::MaximumHandSize(size) => small::maximum_hand_size(size),
        G::SpendAsAnyColor(f) => filters_of(f, G::SpendAsAnyColor),
        G::IgnoreOpponentHexproofFor(f) => filters_of(f, G::IgnoreOpponentHexproofFor),
        G::DyingCausesNoTriggers(f) => filters_of(f, G::DyingCausesNoTriggers),
        G::EnteringCausesNoTriggers(f) => filters_of(f, G::EnteringCausesNoTriggers),
        G::EnteringCausesNoTriggersOf { .. } | G::OfPermanents { .. } => permanent_rules(what),
        G::SpendAnyTypeToCast(f) => filters_of(f, G::SpendAnyTypeToCast),
        G::SpendAsAnyColorToCast(f) => filters_of(f, G::SpendAsAnyColorToCast),
        G::PlayFromExile { cards, any_mana } => exiled::played(cards, any_mana),
        G::CastFromExile {
            cards,
            snow_as_any_color,
        } => exiled::cast(cards, snow_as_any_color),
        G::PlayFromExileOnceEachTurn { cards, any_color } => {
            exiled::played_once_each_turn(cards, any_color)
        }
        G::PlayFromYourExile { cards, spells } => exiled::played_by_exiler(cards, spells),
        // The card table refuses no extra land plays, and the definition check no activations.
        G::ExtraLandPlays(n) => costs::unsigned(n)
            .filter(|&n| n > 0)
            .map(|n| (format!("extra land plays {n}"), G::ExtraLandPlays(n)))
            .collect(),
        G::ExtraLoyaltyActivations(_) | G::ExtraPowerUpActivations(_) => small::activations(what),
        // Of every player's creatures, or of planeswalkers too.
        G::VotesAgain => vec![("may vote".to_owned(), G::MayVoteAgain)],
        G::AttackPlayer(_) => vec![("can't be attacked".to_owned(), G::PlayerBeAttacked)],
        G::PlayerBeAttacked | G::CantAttackMatchingPlaneswalkers { .. } => vec![(
            "nor your planeswalkers".to_owned(),
            G::BeAttackedWithPlaneswalkers,
        )],
        what @ (G::MustBlock(_)
        | G::MustBeBlocked(_)
        | G::RequireBlock { .. }
        | G::MustBlockBy { .. }
        | G::BeBlocked(_)
        | G::BlockedBy { .. }
        | G::BlocksOnly { .. }
        | G::BlocksIfAble { .. }
        | G::ReachAgainst(..)
        | G::BlocksShadow(_)
        | G::BlocksAsThoughShadow(_)
        | G::BlockDespiteLandwalk(_)
        | G::BlockDespite(_)
        | G::AttackDespiteDefender(_)
        | G::AttackAsThoughHasty { .. }
        | G::AttackDespiteDefenderAgainst(_)
        | G::AssignsCombatDamage { .. }
        | G::MustAttack(_)
        | G::GoadedMatching(_)
        | G::BlocksAnyIfAble(_)
        | G::AttacksOthersIfAble(_)
        | G::AttacksPermanentIfAble(..)
        | G::PlayersCreaturesAttackPermanentIfAble(_)
        | G::PlayersCreaturesAttackYouIfAble
        | G::AttackEachOther
        | G::Alone { .. }
        | G::OnlyAttacksAlone(_)
        | G::CombatLimit { .. }
        | G::AttackLimitAgainst(..)
        | G::AttackCost(_)
        | G::AttackCostWithPlaneswalkers(_)
        | G::AttackCostBy(_)
        | G::AttackCostWithPlaneswalkersBy(_)
        | G::AttackCostAnywhereBy(_)
        | G::AttackTaxPerCounter
        | G::WalkerAttackTax(_)
        | G::AttackLifeCost { .. }
        | G::AttackNearest(_)
        | G::AttackHighestLifeOpponent
        | G::AttackCostPart { .. }
        | G::AttackOrBlockCostPart(_)
        | G::BlockCost(_)
        | G::BlockCostAgainst { .. }
        | G::BlockCostBy(_)
        | G::CombatCostOn(_, _)
        | G::AttackCostOn(_, _)
        | G::CombatCostOnBy(..)
        | G::ChooseBlocks(_)
        | G::AttackerChoosesBlocks
        | G::BlocksByRandomPiles
        | G::ChooseAttackers(_)) => combat_neighbours(what, is_static),
    }
}
