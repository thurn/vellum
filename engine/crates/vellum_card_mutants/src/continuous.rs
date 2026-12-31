//! Neighbours of static abilities, replacements and rules.

use vellum_card::{
    Ability, Duration, Filter, LayerSpec, Modification, Objects, Replaced, Replacement, Rewrite,
    Types, Zone,
};

use super::{Kind, Neighbours, costs, here, leak, leak_slice, noted, operands, targets};

mod activation;
mod amounts;
mod assigns;
mod attack_prices;
mod blocked_by;
mod combat;
mod combat_bans;
mod counter_events;
mod exiled;
mod for_each;
mod governed;
pub(super) use governed::rules;
use governed::rules_in;
mod graveyard;
mod keyed;
mod library_top;
mod mana;
mod modifications;
mod other_event;
mod priced;
mod protections;
mod rewrites;
mod same;
mod small;
mod spells;

use amounts::amount_rewrites;
use blocked_by::blocked_by_neighbours;
use counter_events::counter_replacement_events;
use modifications::modifications_of;
use other_event::other_event;
pub(super) use same::bans_the_same_attackers;
use same::{loses_what_it_cant_have, only_adds_noncreatures};
use small::objects_of;
use small::you_control;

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
        out.extend(mana::mana_changes(ability, change));
    }
    if let Some(terms) = ability.graveyard_cast_terms() {
        out.extend(graveyard::each_turn_paying(terms));
    }
    if let Some(&spells) = ability.graveyard_cast() {
        out.extend(graveyard::each_turn_saying(spells, ability));
    }
    if ability.plays_from_outside()
        && let Some(play) = ability.graveyard_play()
    {
        out.extend(graveyard::from_outside_too(play));
    }
    if ability.graveyard_play_lands().is_some()
        && let Some(play) = ability.graveyard_play()
    {
        out.push(graveyard::any_land(play));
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
        // "Loses banding and all 'bands with other' abilities": its second half says nothing more.
        if loses_what_it_cant_have(modification, modifications) {
            continue;
        }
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
    let others: &[Duration] = match duration {
        Duration::EndOfTurn => &[Duration::UntilYourNextTurn, Duration::Indefinite],
        // Ending a turn sooner shows in that turn, and ending as it begins in its main phase.
        Duration::EndOfYourNextTurn => &[Duration::EndOfTurn, Duration::UntilYourNextTurn],
        // Ending as the upkeep begins shows in that upkeep, and lasting for good after it.
        Duration::UntilEndOfYourNextUpkeep => {
            &[Duration::UntilYourNextUpkeep, Duration::Indefinite]
        }
        // "Until end of combat" lasting the turn shows in the second main phase.
        Duration::EndOfCombat | Duration::ControllersNextCombat => &[Duration::EndOfTurn],
        // Lasting for good shows once what the duration follows (a source, counter or card) is gone.
        Duration::WhileSource(_)
        | Duration::WhileAffectedHas(_)
        | Duration::WhileAffectedTapped
        | Duration::WhileMonarch(_)
        | Duration::WhileAffectedMatches(_)
        | Duration::WhileSourceTappedAnd(_)
        | Duration::WhileAttachedToIt(_)
        | vellum_card::Duration::WhileTapped(_)
        | Duration::UntilAnotherExiledWithThis
        | Duration::UntilThisCardCastFromExile
        | Duration::UntilTurnedFaceDown
        // Lasting for good shows once control has changed again.
        | Duration::WhileSameController
        // Lasting for good shows once a player has cast such a spell.
        | Duration::UntilPlayerCasts(_) => &[Duration::Indefinite],
        // Lasting the turn shows in the end step.
        Duration::UntilNextEndStep
        // Ending with this turn shows in the next one, and lasting for good in the one after.
        | Duration::EndOfNextTurn
        // Ending with the turn alone shows once the card has left the top of the library.
        | Duration::WhileTopOfLibrary
        // Ending with the turn alone shows once a player has rolled the number.
        | Duration::EndOfTurnOrRolled(_)
        // Ending with the turn shows in the next turn, and lasting for good after the untap step.
        | Duration::UntilTheirNextUntapStep(_) => &[Duration::EndOfTurn, Duration::Indefinite],
        Duration::UntilYourNextTurn
        | Duration::UntilYourNextEndStep
        | Duration::UntilYourNextUpkeep
        | Duration::EndOfTheirNextTurn
        | Duration::UntilTheirNextEndStep
        | Duration::UntilTheirNextTurn(_)
        | Duration::DuringTheirNextTurn
        | Duration::Indefinite
        | Duration::WhileControlled
        | Duration::WhileAnyCarriedExiled
        | Duration::WhileFirstCarriedRemains
        | Duration::WhilePlayerHas(_)
        | Duration::ThatCombat
        | Duration::ThroughNextCombat(_)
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
    let mut numbers = |n, build: &dyn Fn(u8) -> Rewrite| {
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
        Rewrite::EntersTappedUnlessFewLands(n) => numbers(n, &Rewrite::EntersTappedUnlessFewLands),
        Rewrite::EntersTappedUnlessPayLife(n) => numbers(n, &Rewrite::EntersTappedUnlessPayLife),
        Rewrite::EnterTappedForCounters(kind, n) => {
            numbers(n, &|n| Rewrite::EnterTappedForCounters(kind, n));
        }
        Rewrite::Dredge(n) => numbers(n, &Rewrite::Dredge),
        Rewrite::ScryFirst(n) => numbers(n, &Rewrite::ScryFirst),
        Rewrite::DrawFirst(n) => numbers(n, &Rewrite::DrawFirst),
        Rewrite::Multiply(n) => numbers(n, &Rewrite::Multiply),
        Rewrite::Plus(n) => numbers(n, &Rewrite::Plus),
        Rewrite::Prevent(n) => numbers(n, &Rewrite::Prevent),
        Rewrite::PreventAllIfAtMost(n) => numbers(n, &Rewrite::PreventAllIfAtMost),
        Rewrite::AtMost(n) => numbers(n, &Rewrite::AtMost),
        Rewrite::Minus(n) => numbers(n, &Rewrite::Minus),
        Rewrite::SearchTop(n) => numbers(n, &Rewrite::SearchTop),
        Rewrite::DamageLifeFloor(n) => numbers(n, &Rewrite::DamageLifeFloor),
        Rewrite::PaidRerollOnce(n) => numbers(n, &Rewrite::PaidRerollOnce),
        Rewrite::AdjustDie {
            payment: vellum_card::DieAdjustmentPayment::Life(n),
            once_each_turn,
        } => numbers(n, &|n| Rewrite::AdjustDie {
            payment: vellum_card::DieAdjustmentPayment::Life(n),
            once_each_turn,
        }),
        Rewrite::EnterWithRolledBasePt { sides } => {
            numbers(sides, &|sides| Rewrite::EnterWithRolledBasePt { sides });
        }
        Rewrite::ExchangeDieWithBasePt { sides } => {
            numbers(sides, &|sides| Rewrite::ExchangeDieWithBasePt { sides });
        }
        Rewrite::OneThenChangeRule | Rewrite::SplitOpponentDraw => numbers(1, &Rewrite::Plus),
        Rewrite::Choose(..)
        | Rewrite::ChooseNamesWithOpponent { .. }
        | Rewrite::ChooseRandomNumber { .. }
        | Rewrite::EnterWithRolledCounters(_)
        | Rewrite::ChooseSharedCardType(_)
        | Rewrite::ChooseKeywords { .. } => {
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
            for_each::for_each_rewrite(action, per, filter)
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
    rewrites::counter_rewrites(replacement, &mut out);
    rewrites::copy_rewrites(replacement, &mut out);
    rewrites::form_rewrites(replacement, &mut out);
    rewrites::chosen_permanents(replacement, &mut out);
    rewrites::other_rewrites(replacement, &mut out);
    rewrites::bottomed(replacement, &mut out);
    rewrites::entering_changes(replacement, &mut out);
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
