//! Neighbours of static abilities, replacements and rules.

use vellum_card::{
    Ability, Duration, Filter, Governed, LayerSpec, Modification, Objects, Replaced, Replacement,
    Rewrite, RuleChange, Types, When, Zone,
};

use super::{Kind, Neighbours, costs, here, leak, leak_slice, noted, operands, targets};

mod amounts;
mod assigns;
mod blocked_by;
mod combat;
mod counter_events;
mod exiled;
mod graveyard;
mod keyed;
mod library_top;
mod modifications;
mod other_event;
mod protections;
mod same;
mod small;
mod spells;

use amounts::amount_rewrites;
use blocked_by::blocked_by_neighbours;
use combat::combat_neighbours;
use counter_events::counter_replacement_events;
use keyed::{
    evidence_instead_neighbours, free_once_neighbours, grant_warp_neighbours,
    granted_emerge_neighbours, granted_payment_neighbours, keyed_cost_neighbours, life_neighbours,
};
use modifications::modifications_of;
use other_event::other_event;
pub(super) use same::bans_the_same_attackers;
use same::{loses_what_it_cant_have, only_adds_noncreatures};
use small::{
    activate_abilities, lands_from_the_other_zone, permanent_rules, player_rule_neighbours,
    skipped_steps, triggers_again, you_control, zone_governed,
};
use small::{filters_of, objects_of};
use spells::{
    ability_cost_neighbours, ability_costs_by_neighbours, alternative_cost_neighbours,
    spell_cap_neighbours, spell_cost_neighbours, unlock_cost_neighbours, untap_limit_neighbours,
};

pub(super) fn abilities(ability: &Ability) -> Vec<(&'static str, Kind, String, Ability)> {
    let mut out = Vec::new();
    if let Some(layer) = ability.layer() {
        for (field, kind, name, layer) in layers(layer) {
            if !layer.needs_a_resolution() {
                out.push((field, kind, name, Ability::static_ability(leak(layer))));
            }
        }
    }
    if let Some(replacement) = ability.replacement() {
        for (field, kind, name, replacement) in replacements(replacement) {
            out.push((field, kind, name, Ability::replacing(leak(replacement))));
        }
    }
    if ability.kind() == vellum_card::AbilityKind::Static
        && let Some(rule) = ability.rule()
    {
        for (kind, name, rule) in rules_in(rule, true) {
            out.push(("rule", kind, name, Ability::rule_change(leak(rule))));
        }
    }
    if let Some(change) = ability.changes_mana() {
        out.extend(small::mana_changes(ability, change));
    }
    if let Some(terms) = ability.graveyard_cast_terms() {
        out.extend(graveyard::each_turn_paying(terms));
    }
    if let (Some(&spells), Some(counter)) =
        (ability.graveyard_cast(), ability.graveyard_cast_counter())
    {
        out.extend(graveyard::each_turn_entering(spells, counter));
    }
    if ability.plays_from_outside()
        && let Some(play) = ability.graveyard_play()
    {
        out.extend(graveyard::from_outside_too(play));
    }
    out
}

fn filters(filter: Filter) -> Neighbours<Filter> {
    filters_in(filter, targets::Scope::Battlefield)
}

fn filters_in(filter: Filter, scope: targets::Scope) -> Neighbours<Filter> {
    here("Filter", &filter, other_filters(filter, scope))
}

/// [`filters`], recording no site for `filter` itself.
fn other_filters(filter: Filter, scope: targets::Scope) -> Neighbours<Filter> {
    let mut out = targets::parts_in(filter, scope);
    if out.is_empty()
        && !matches!(
            filter,
            Filter::Any | Filter::All(_) | Filter::AnyOf(_) | Filter::Not(_)
        )
    {
        out.push(("filter any".to_owned(), Filter::Any));
    }
    out
}

fn affected(objects: Objects) -> Neighbours<Objects> {
    here("Objects", &objects, other_affected(objects))
}

/// [`affected`], recording no site for `objects` itself.
fn other_affected(objects: Objects) -> Neighbours<Objects> {
    match objects {
        Objects::This | Objects::AttachedTo => vec![(
            "all creatures".to_owned(),
            Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::Types(Types::CREATURE),
            },
        )],
        Objects::All { zone, filter } => filters_in(filter, targets::Scope::for_zone(zone))
            .into_iter()
            .map(|(name, filter)| (name, Objects::All { zone, filter }))
            .collect(),
        Objects::Everywhere(filter) => filters_in(filter, targets::Scope::Card)
            .into_iter()
            .map(|(name, filter)| (name, Objects::Everywhere(filter)))
            .collect(),
        Objects::Other(inner) => affected(*inner)
            .into_iter()
            .map(|(name, o)| (name, Objects::Other(leak(o))))
            .collect(),
        _ => operands::other_objects(objects),
    }
}

fn layers(layer: &LayerSpec) -> Vec<(&'static str, Kind, String, LayerSpec)> {
    let mut out = Vec::new();
    for (name, affected) in affected(layer.affected) {
        if only_adds_noncreatures(layer.affected, affected, layer.modifications) {
            continue;
        }
        out.push((
            "affected",
            Kind::StaticAffected,
            name,
            LayerSpec { affected, ..*layer },
        ));
    }
    if let Some(condition) = layer.condition {
        for (name, changed) in
            operands::conditions_matching(condition, &|c| !c.needs_a_resolution())
        {
            out.push((
                "condition",
                Kind::StaticCondition,
                name,
                LayerSpec {
                    condition: Some(changed),
                    ..*layer
                },
            ));
        }
    }
    for (index, &modification) in layer.modifications.iter().enumerate() {
        let mut modifications = layer.modifications.to_vec();
        modifications.remove(index);
        let changes = modifications_of(modification);
        noted("Modification", &modification, 1 + changes.len());
        if !loses_what_it_cant_have(modification, layer.modifications) {
            out.push((
                "modification",
                Kind::StaticModification,
                format!("{index} drop"),
                LayerSpec {
                    modifications: leak_slice(modifications),
                    ..*layer
                },
            ));
        }
        for (name, changed) in changes {
            let mut modifications = layer.modifications.to_vec();
            modifications[index] = changed;
            out.push((
                "modification",
                Kind::StaticModification,
                format!("{index} {name}"),
                LayerSpec {
                    modifications: leak_slice(modifications),
                    ..*layer
                },
            ));
        }
    }
    out
}

/// The neighbours of a resolving `Effect::Modify`'s modifications and duration: each
/// modification dropped, each changed to a neighbouring value, and each other duration.
pub(super) fn modify_neighbours(
    modifications: &'static [Modification],
    duration: Duration,
) -> Vec<(Kind, String, &'static [Modification], Duration)> {
    let mut out = Vec::new();
    for (index, &modification) in modifications.iter().enumerate() {
        let mut dropped = modifications.to_vec();
        dropped.remove(index);
        let changes = modifications_of(modification);
        noted("Modification", &modification, 1 + changes.len());
        out.push((
            Kind::ModifyModification,
            format!("{index} drop"),
            leak_slice(dropped),
            duration,
        ));
        for (name, changed) in changes {
            let mut list = modifications.to_vec();
            list[index] = changed;
            out.push((
                Kind::ModifyModification,
                format!("{index} {name}"),
                leak_slice(list),
                duration,
            ));
        }
    }
    // Only a temporary effect has neighbours a scenario can tell apart without its own turn
    // structure: end-of-turn, combat- and source-bound durations last longer under the next one.
    let others: &[Duration] = match duration {
        Duration::EndOfTurn => &[Duration::UntilYourNextTurn, Duration::Indefinite],
        // Ending a turn sooner shows in that turn, and ending as it begins in its main phase.
        Duration::EndOfYourNextTurn => &[Duration::EndOfTurn, Duration::UntilYourNextTurn],
        // "Until end of combat" lasting the turn shows in the second main phase.
        Duration::EndOfCombat | Duration::ControllersNextCombat => &[Duration::EndOfTurn],
        // Lasting for good shows once what the duration follows (a source, counter or card) is gone.
        Duration::WhileSource(_)
        | Duration::WhileAffectedHas(_)
        | Duration::WhileAffectedTapped
        | Duration::WhileAffectedMatches(_)
        | Duration::WhileAttachedToIt(_)
        | Duration::UntilAnotherExiledWithThis
        | Duration::UntilThisCardCastFromExile
        | Duration::UntilTurnedFaceDown => &[Duration::Indefinite],
        // Lasting the turn shows in the end step.
        Duration::UntilNextEndStep => &[Duration::EndOfTurn, Duration::Indefinite],
        Duration::UntilYourNextTurn
        | Duration::UntilYourNextEndStep
        | Duration::UntilYourNextUpkeep
        | Duration::EndOfTheirNextTurn
        | Duration::UntilTheirNextTurn(_)
        | Duration::DuringTheirNextTurn
        | Duration::Indefinite
        | Duration::WhileControlled
        | Duration::WhileAnyCarriedExiled
        | Duration::WhileAttached => &[],
    };
    for &other in others {
        out.push((
            Kind::ModifyDuration,
            format!("lasting {other:?}"),
            modifications,
            other,
        ));
    }
    out
}

fn replacement_events(
    replacement: &Replacement,
    out: &mut Vec<(&'static str, Kind, String, Replacement)>,
) {
    if replacement.replaces != Replaced::None {
        out.push((
            "replacement event",
            Kind::ReplacementEvent,
            "disabled".to_owned(),
            Replacement {
                replaces: Replaced::None,
                ..*replacement
            },
        ));
    }
    if let Some(replaces) = other_event(replacement.replaces) {
        out.push((
            "replacement event",
            Kind::ReplacementEvent,
            format!("{replaces:?}"),
            Replacement {
                replaces,
                ..*replacement
            },
        ));
    }
    for (name, replaces) in operands::replacement_players(replacement.replaces) {
        out.push((
            "replacement event",
            Kind::ReplacementEvent,
            name,
            Replacement {
                replaces,
                ..*replacement
            },
        ));
    }
    if let Replaced::Damage(matching) = replacement.replaces {
        for (name, replaces) in small::damage_match_neighbours(matching) {
            out.push((
                "replacement event",
                Kind::ReplacementEvent,
                name,
                Replacement {
                    replaces,
                    ..*replacement
                },
            ));
        }
    }
    // A creature of anyone's, or any permanent of yours, exploring.
    if let Replaced::Explore(explorers) = replacement.replaces {
        for (name, changed) in filters(*explorers) {
            out.push((
                "replacement event",
                Kind::ReplacementEvent,
                name,
                Replacement {
                    replaces: Replaced::Explore(leak(changed)),
                    ..*replacement
                },
            ));
        }
    }
    // A planeswalker of anyone's, or of another type.
    if let Replaced::AllLoyaltyFromDamage(planeswalkers) = replacement.replaces {
        for (name, changed) in filters(*planeswalkers) {
            out.push((
                "replacement event",
                Kind::ReplacementEvent,
                name,
                Replacement {
                    replaces: Replaced::AllLoyaltyFromDamage(leak(changed)),
                    ..*replacement
                },
            ));
        }
    }
    if let Replaced::Counters {
        objects,
        kind,
        only_effects,
        by,
        players,
    } = replacement.replaces
    {
        counter_replacement_events(replacement, objects, kind, only_effects, [by, players], out);
    }
}

/// Every neighbour of a replacement: another event, or another thing that happens instead.
pub(super) fn replacements(
    replacement: &Replacement,
) -> Vec<(&'static str, Kind, String, Replacement)> {
    let mut out = Vec::new();
    replacement_events(replacement, &mut out);
    noted("Replaced", &replacement.replaces, out.len());
    let events = out.len();
    let rewrite = |rewrite| Replacement {
        rewrite,
        ..*replacement
    };
    if replacement.rewrite != Rewrite::None {
        out.push((
            "replacement rewrite",
            Kind::ReplacementRewrite,
            "disabled".to_owned(),
            rewrite(Rewrite::None),
        ));
    }
    let mut numbers = |n, build: fn(u8) -> Rewrite| {
        out.extend(costs::unsigned(n).map(|n| {
            (
                "replacement rewrite",
                Kind::ReplacementRewrite,
                n.to_string(),
                rewrite(build(n)),
            )
        }));
    };
    match replacement.rewrite {
        Rewrite::EntersTappedUnlessFewLands(n) => numbers(n, Rewrite::EntersTappedUnlessFewLands),
        Rewrite::EntersTappedUnlessPayLife(n) => numbers(n, Rewrite::EntersTappedUnlessPayLife),
        Rewrite::Dredge(n) => numbers(n, Rewrite::Dredge),
        Rewrite::ScryFirst(n) => numbers(n, Rewrite::ScryFirst),
        Rewrite::DrawFirst(n) => numbers(n, Rewrite::DrawFirst),
        Rewrite::Multiply(n) => numbers(n, Rewrite::Multiply),
        Rewrite::Plus(n) => numbers(n, Rewrite::Plus),
        Rewrite::Prevent(n) => numbers(n, Rewrite::Prevent),
        Rewrite::Minus(n) => numbers(n, Rewrite::Minus),
        Rewrite::SearchTop(n) => numbers(n, Rewrite::SearchTop),
        Rewrite::DamageLifeFloor(n) => numbers(n, Rewrite::DamageLifeFloor),
        Rewrite::OneThenChangeRule => numbers(1, Rewrite::Plus),
        Rewrite::Choose(..) | Rewrite::ChooseRandomNumber { .. } => {
            if let Some((name, other)) = small::chosen_rewrite(replacement.rewrite) {
                out.push((
                    "replacement rewrite",
                    Kind::ReplacementRewrite,
                    name.to_owned(),
                    rewrite(other),
                ));
            }
        }
        _ => out.extend(amount_rewrites(replacement)),
    }
    if let Rewrite::EntersTappedUnlessYouControl(n, filter) = replacement.rewrite {
        out.extend(you_control(n, filter).map(|(name, r)| {
            (
                "replacement rewrite",
                Kind::ReplacementRewrite,
                name,
                rewrite(r),
            )
        }));
    }
    if let Rewrite::ForEach {
        action,
        per,
        filter,
    } = replacement.rewrite
    {
        out.extend(
            modifications::for_each_rewrite(action, per, filter)
                .into_iter()
                .map(|(name, r)| {
                    (
                        "replacement rewrite",
                        Kind::ReplacementRewrite,
                        name,
                        rewrite(r),
                    )
                }),
        );
    }
    modifications::counter_rewrites(replacement, &mut out);
    modifications::copy_rewrites(replacement, &mut out);
    modifications::form_rewrites(replacement, &mut out);
    modifications::chosen_permanents(replacement, &mut out);
    modifications::other_rewrites(replacement, &mut out);
    modifications::bottomed(replacement, &mut out);
    if let Rewrite::ToZone(zone) = replacement.rewrite {
        out.extend(operands::zones(zone).into_iter().map(|(name, zone)| {
            (
                "replacement rewrite",
                Kind::ReplacementRewrite,
                name,
                rewrite(Rewrite::ToZone(zone)),
            )
        }));
    }
    noted("Rewrite", &replacement.rewrite, out.len() - events);
    out
}

pub(super) fn rules(rule: &RuleChange) -> Vec<(Kind, String, RuleChange)> {
    rules_in(rule, false)
}

fn rules_in(rule: &RuleChange, is_static: bool) -> Vec<(Kind, String, RuleChange)> {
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

#[expect(clippy::too_many_lines, reason = "one arm per kind of rule change")]
fn governed(what: Governed, is_static: bool) -> Neighbours<Governed> {
    use Governed as G;
    match what {
        G::TakeStep(step) => skipped_steps(step),
        G::TakePhase(phase) => small::skipped_phases(phase),
        G::CastFromZone { .. } | G::PlayFromZone { .. } | G::EnterFromZone { .. } => {
            zone_governed(what)
        }
        G::CastSpells(f) => filters_of(f, G::CastSpells),
        G::CastNamed(named) => vec![spells::another_named_ban(named)],
        G::ActivateLoyaltyAbilities(o) => objects_of(o, G::ActivateLoyaltyAbilities),
        G::ActivateAbilitiesOf(o) => objects_of(o, G::ActivateAbilitiesOf),
        G::Block(o) => {
            let mut out = vec![("attack".to_owned(), G::Attack(o))];
            out.extend(combat::banned_blocker(o, is_static));
            out
        }
        G::AttackOrBlock(o) => combat::either_ban(o),
        G::AttackYouOrYourPlaneswalkers(o) => combat::ban_on_attacking_you(o),
        G::AttackYou(o) => vec![(
            "attack you or planeswalkers".to_owned(),
            G::AttackYouOrYourPlaneswalkers(o),
        )],
        G::UnlessGreaterPower {
            attack,
            block,
            creatures,
        } => vec![(
            "alone instead of greater power".to_owned(),
            G::Alone {
                attack,
                block,
                creatures,
            },
        )],
        G::AttackItsOwner(o) => combat::ban_on_attacking_its_owner(o),
        G::BlockAnyNumber(o) => objects_of(o, G::BlockAnyNumber),
        G::BlockThoughTapped(o) => objects_of(o, G::BlockThoughTapped),
        G::BlockAdditional(o, more) => combat::blocks_more(o, more),
        G::BlockAdditionalAmount(o, more) => combat::blocks_counted(o, more),
        G::UntapInUntapStep(o) => combat::kept_tapped(o),
        G::LegendRule(o) => objects_of(o, G::LegendRule),
        G::RemoveDamageInCleanup(o) => objects_of(o, G::RemoveDamageInCleanup),
        G::BeSacrificed(o) => objects_of(o, G::BeSacrificed),
        G::Regenerate(o) => objects_of(o, G::Regenerate),
        G::CantPhaseIn(o) => objects_of(o, G::CantPhaseIn),
        G::CantUntap(o) => objects_of(o, G::CantUntap),
        G::BecomeSuspected(_) | G::Crew(_) | G::Transform(_) => small::creature_ban(what),
        G::UntapOnlyChosenType(types) => small::fewer_types_to_untap(types),
        G::UntapAtMost { permanents, limit } => untap_limit_neighbours(permanents, limit),
        G::TurnFaceUp(o) => objects_of(o, G::TurnFaceUp),
        G::IgnoreHexproof(_) | G::TriggerWard(_) => small::hexproof_or_ward(what),
        G::CantBeTargetedByOpponents(o) => objects_of(o, G::CantBeTargetedByOpponents),
        G::CantBeTargetedByOpponentsSpells { objects: o, spells } => small::untargetable(o, spells),
        G::CantBeTargetedByOpponentsAbilities {
            objects: o,
            sources,
        } => small::untargetable_by_abilities(o, sources),
        G::TargetedBySource(o, sources) => small::untargetable_by_source(o, sources),
        // Anyone's spells and abilities, not only those `by` accepts.
        G::CounterBy { objects, .. } => vec![("any countering".to_owned(), G::Counter(objects))],
        // Only the opponents' spells.
        G::CantBeTargetedBySpells { objects, spells } => vec![(
            "opponents' spells".to_owned(),
            G::CantBeTargetedByOpponentsSpells { objects, spells },
        )],
        G::CantTargetWithAbilities(o) => objects_of(o, G::CantTargetWithAbilities),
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
        // The spells alone, so that an ability can be countered.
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
        } => activate_abilities(sources, mana_abilities),
        // The same ban on loyalty abilities too, or on nothing but the abilities of permanents.
        G::ActivateAbilitiesExceptManaAndLoyalty(_) => vec![(
            "loyalty abilities too".to_owned(),
            G::ActivateAbilities {
                sources: vellum_card::AbilitySources::Matching(vellum_card::Filter::Any),
                mana_abilities: false,
            },
        )],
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
        G::PlayExiledWithThis
        | G::PlayExiledWithThisForLess(_)
        | G::PlayOwnExiledWithThis
        | G::PlayOwnExiledThisTurn => exiled::played_linked(what),
        G::CastOwnedExiledWithThis {
            spells,
            enters_with,
        } => exiled::owned(spells, enters_with),
        // Free cycling has no number, source or other kind of ability to vary.
        G::AbilityCosts(cost) if cost.only == vellum_card::CostedAbilities::FreeCycling => {
            Vec::new()
        }
        G::AbilityCosts(cost) => ability_cost_neighbours(cost),
        G::AbilityCostsBy { cost, less } => ability_costs_by_neighbours(cost, less),
        G::UnlockCosts(change) => unlock_cost_neighbours(change),
        G::AlternativeCost { .. } => alternative_cost_neighbours(what),
        G::KeyedCost {
            spells,
            keyword,
            cost,
        } => keyed_cost_neighbours(spells, keyword, cost),
        G::GraveyardKeyed { .. } => keyed::graveyard_keyed_neighbours(what),
        G::GrantWarp { cards, cost } => grant_warp_neighbours(cards, cost),
        G::CastFreeOnceEachTurn { spells, from } => free_once_neighbours(spells, from),
        G::CollectEvidenceInstead { spells, evidence } => {
            evidence_instead_neighbours(spells, evidence)
        }
        G::GrantPayment { spells, keyword } => granted_payment_neighbours(spells, keyword),
        G::LifeForMana(_)
        | G::LifeForLess { .. }
        | G::PayLifeFromLibrary
        | G::PayLifeToCastOrActivate
        | G::ForbidManaLifeAndNonlandSacrifice
        | G::ForbidLifeAndCreatureSacrifice
        | G::ManaAbilitiesCostLife { .. } => life_neighbours(what),
        G::GrantEmerge { spells } => granted_emerge_neighbours(spells),
        G::GrantMadness(cards) => filters_of(cards, G::GrantMadness),
        G::PayManaValueInstead(spells) => filters_of(spells, G::PayManaValueInstead),
        G::GrantRebound(spells) => filters_of(spells, G::GrantRebound),
        G::GrantSplitSecond(spells) => filters_of(spells, G::GrantSplitSecond),
        G::GrantConspire(spells) => filters_of(spells, G::GrantConspire),
        G::PayMoreForCounters { spells, counter } => {
            filters_of(spells, |spells| G::PayMoreForCounters { spells, counter })
        }
        G::GrantReplicate(spells) => filters_of(spells, G::GrantReplicate),
        G::GrantReplicateCost { spells, cost } => keyed::written_replicate_neighbours(spells, cost),
        G::SpellXAtMost(max) => spells::x_limit_neighbours(max),
        G::CountedAsNamedBySpell { by_spell, .. } => spells::other_name_neighbours(by_spell),
        G::CantTargetWhenCasting(refused) => spells::cast_target_neighbours(refused),
        // An equip ability's rule has no other meaning, and no card says it of another object.
        // Goaded: only `Effect::Goad` starts it, and its own neighbours change what it goads.
        // Counters a player can't get: a mutant of the replacement starting it changes the count.
        // Umbra armor: read only of the Aura itself, whose condition has its own.
        G::Equip(_)
        | G::SpendAnyTypeToActivate(_)
        | G::SpendColorAsAnyColor(..)
        | G::Goaded
        | G::UmbraArmor(_)
        | G::GetCounters(_)
        | G::GetAnyCounters
        | G::DrawDuringDrawStepOf(_)
        | G::TargetGraveyardCards
        | G::CantSearchLibraryByOpponents
        | G::SearchLibraries
        | G::BlockSameSector
        | G::CycleCards
        | G::EchoCostZero
        | G::MorphCost(_)
        | G::Ignored
        | G::SpendAsAnyColorForAnything
        | G::CantCauseDiscardOrSacrifice
        | G::CantCauseSacrifice
        | G::IgnoreOpponentHexproof
        | G::MustAttackYouOrPlaneswalkers
        | G::AllAttackIfAnyDoes
        | G::BeAttackedWithPlaneswalkers
        | G::LookAtExiledWithThis => Vec::new(),
        G::PreventDamageBy {
            combat_only,
            source,
        } => combat::prevention(combat_only, Some(source)),
        G::PreventDamage { combat_only } => combat::prevention(combat_only, None),
        G::AttacksPlayerIfAble(objects) => operands::objects_matching(objects, &|o| {
            super::effects::accepted(vellum_card::Effect::ChangeRule {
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
        G::PlayLandsNamed(_) => vec![("every land".to_owned(), G::PlayLands)],
        G::PlayLandsFrom(zone) => lands_from_the_other_zone(zone),
        G::PlayMatchingLandsFrom { zone, lands } => small::matching_lands(zone, lands),
        G::CastFromLibraryTop { spells, pay_life } => {
            library_top::neighbours(filters(spells), spells, pay_life)
        }
        G::CastFromLibraryTopOnceEachTurn { spells } => {
            library_top::once_each_turn(filters(spells), spells)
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
        G::CastFromOwnGraveyardExiling(spells) => graveyard::own_exiling(spells),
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
        // The card table refuses no extra land plays, and the definition check no activations.
        G::ExtraLandPlays(n) => costs::unsigned(n)
            .filter(|&n| n > 0)
            .map(|n| (format!("extra land plays {n}"), G::ExtraLandPlays(n)))
            .collect(),
        G::ExtraLoyaltyActivations(_) | G::ExtraPowerUpActivations(_) => small::activations(what),
        G::PlayerBeAttacked | G::CantAttackMatchingPlaneswalkers { .. } => vec![(
            "nor your planeswalkers".to_owned(),
            G::BeAttackedWithPlaneswalkers,
        )],
        what @ (G::MustBlock(_)
        | G::MustBeBlocked(_)
        | G::RequireBlock { .. }
        | G::BeBlocked(_)
        | G::BlockedBy { .. }
        | G::BlocksOnly { .. }
        | G::BlocksIfAble { .. }
        | G::ReachAgainst(..)
        | G::BlocksShadow(_)
        | G::BlockDespiteLandwalk(_)
        | G::AttackDespiteDefender(_)
        | G::AssignsCombatDamage { .. }
        | G::MustAttack(_)
        | G::GoadedMatching(_)
        | G::BlocksAnyIfAble(_)
        | G::AttacksOthersIfAble(_)
        | G::AttacksPermanentIfAble(..)
        | G::PlayersCreaturesAttackPermanentIfAble(_)
        | G::Alone { .. }
        | G::OnlyAttacksAlone(_)
        | G::CombatLimit { .. }
        | G::AttackCost(_)
        | G::AttackCostWithPlaneswalkers(_)
        | G::AttackCostWithPlaneswalkersBy(_)
        | G::AttackCostPart { .. }
        | G::BlockCost(_)
        | G::CombatCostOn(_, _)
        | G::CombatCostOnBy(..)
        | G::ChooseBlocks(_)
        | G::ChooseAttackers(_)) => combat_neighbours(what, is_static),
    }
}
