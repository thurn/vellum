//! Neighbours of static abilities, replacements and rules.

use vellum_card::{
    Ability, AbilitySources, ChosenKind, CounterKind, Draws, Duration, Filter, Governed, LayerSpec,
    Modification, Objects, Replaced, Replacement, Rewrite, RuleChange, Types, When, Zone,
};

use super::{Kind, Neighbours, costs, here, leak, leak_slice, noted, operands, targets};

mod assigns;
mod blocked_by;
mod combat;
mod modifications;
mod small;
mod spells;
use blocked_by::blocked_by_neighbours;
use combat::combat_neighbours;
use modifications::modifications_of;
use small::{player_rule_neighbours, skipped_steps};
use spells::{ability_cost_neighbours, spell_cap_neighbours, spell_cost_neighbours};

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
    if let Some(rule) = ability.rule() {
        for (kind, name, rule) in rules_in(rule, true) {
            out.push(("rule", kind, name, Ability::rule_change(leak(rule))));
        }
    }
    if let Some(change) = ability.changes_mana() {
        out.extend(small::mana_changes(change));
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
        out.push((
            "modification",
            Kind::StaticModification,
            format!("{index} drop"),
            LayerSpec {
                modifications: leak_slice(modifications),
                ..*layer
            },
        ));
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
    // Only a temporary effect has a duration whose neighbours a scenario can tell apart without
    // a turn structure of its own: end-of-turn lasts longer into the next turn, and combat- or
    // source-bound durations last longer under the next duration.
    let others: &[Duration] = match duration {
        Duration::EndOfTurn => &[Duration::UntilYourNextTurn, Duration::Indefinite],
        // Ending a turn sooner shows in the next turn, and ending as that turn begins shows in
        // its main phase.
        Duration::EndOfYourNextTurn => &[Duration::EndOfTurn, Duration::UntilYourNextTurn],
        // "Until end of combat" lasting the turn shows in the second main phase.
        Duration::EndOfCombat => &[Duration::EndOfTurn],
        // A duration bound to the source lasting for good shows once the source leaves.
        Duration::WhileSource(_) => &[Duration::Indefinite],
        Duration::UntilYourNextTurn
        | Duration::UntilYourNextEndStep
        | Duration::Indefinite
        | Duration::WhileControlled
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
    let event = match replacement.replaces {
        Replaced::Draw(player, draws) => Some(Replaced::Draw(
            player,
            match draws {
                Draws::Each => Draws::ExceptFirstInDrawStep,
                Draws::ExceptFirstInDrawStep | Draws::Nth(_) | Draws::FirstTo(_) => Draws::Each,
            },
        )),
        Replaced::Enters { objects, not_cast } => Some(Replaced::Enters {
            objects,
            not_cast: !not_cast,
        }),
        _ => None,
    };
    if let Some(replaces) = event {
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
    if let Replaced::Counters {
        objects,
        kind,
        only_effects,
    } = replacement.replaces
    {
        counter_replacement_events(replacement, objects, kind, only_effects, out);
    }
}

fn counter_replacement_events(
    replacement: &Replacement,
    objects: &'static Filter,
    kind: Option<CounterKind>,
    only_effects: bool,
    out: &mut Vec<(&'static str, Kind, String, Replacement)>,
) {
    for (name, changed) in filters(*objects) {
        out.push((
            "replacement event",
            Kind::ReplacementEvent,
            name,
            Replacement {
                replaces: Replaced::Counters {
                    objects: leak(changed),
                    kind,
                    only_effects,
                },
                ..*replacement
            },
        ));
    }
    let kinds = match kind {
        Some(_) => vec![None],
        None => vec![Some(CounterKind::PlusOne)],
    };
    let flipped = kinds
        .into_iter()
        .map(|kind| (kind, only_effects))
        .chain([(kind, !only_effects)]);
    for (kind, only_effects) in flipped {
        let replaces = Replaced::Counters {
            objects,
            kind,
            only_effects,
        };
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
}

fn replacements(replacement: &Replacement) -> Vec<(&'static str, Kind, String, Replacement)> {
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
        Rewrite::Multiply(n) => numbers(n, Rewrite::Multiply),
        Rewrite::Plus(n) => numbers(n, Rewrite::Plus),
        Rewrite::PlusAmount(amount) => {
            out.extend(operands::amounts(*amount).into_iter().map(|(name, n)| {
                (
                    "replacement rewrite",
                    Kind::ReplacementRewrite,
                    name,
                    rewrite(Rewrite::PlusAmount(leak(n))),
                )
            }));
        }
        Rewrite::Choose(ChosenKind::Player, filter) => out.push((
            "replacement rewrite",
            Kind::ReplacementRewrite,
            "Opponent".to_owned(),
            rewrite(Rewrite::Choose(ChosenKind::Opponent, filter)),
        )),
        Rewrite::Choose(ChosenKind::Opponent, filter) => out.push((
            "replacement rewrite",
            Kind::ReplacementRewrite,
            "Player".to_owned(),
            rewrite(Rewrite::Choose(ChosenKind::Player, filter)),
        )),
        _ => {}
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
            for_each_rewrite(action, per, filter)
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

/// The neighbours of "enters with `per` +1/+1 counters for each [`filter`] sacrificed/revealed"
/// (devour, amplify): another count, and the filter's neighbours.
fn for_each_rewrite(
    action: vellum_card::EntryAction,
    per: u8,
    filter: &'static Filter,
) -> Neighbours<Rewrite> {
    let mut out: Neighbours<Rewrite> = costs::unsigned(per)
        .filter(|&n| n >= 1)
        .map(|n| {
            (
                n.to_string(),
                Rewrite::ForEach {
                    action,
                    per: n,
                    filter,
                },
            )
        })
        .collect();
    let scope = match action {
        vellum_card::EntryAction::Sacrifice => targets::Scope::Battlefield,
        vellum_card::EntryAction::RevealFromHand => targets::Scope::Card,
    };
    out.extend(
        targets::filters_in(*filter, scope)
            .into_iter()
            .map(|(name, changed)| {
                (
                    name,
                    Rewrite::ForEach {
                        action,
                        per,
                        filter: leak(changed),
                    },
                )
            }),
    );
    out
}

/// The neighbours of "enters tapped unless you control `n` or more [`filter`]": another count,
/// and the filter's neighbours.
fn you_control(n: u8, filter: &'static Filter) -> impl Iterator<Item = (String, Rewrite)> {
    let counts = costs::unsigned(n).map(move |n| {
        (
            n.to_string(),
            Rewrite::EntersTappedUnlessYouControl(n, filter),
        )
    });
    let filters = filters(*filter)
        .into_iter()
        .map(move |(name, f)| (name, Rewrite::EntersTappedUnlessYouControl(n, leak(f))));
    counts.chain(filters)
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
        When::Optionally => Some(When::Never),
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

fn zone_governed(what: Governed) -> Neighbours<Governed> {
    use Governed as G;
    if let G::CastFromZone { zones, spells } = what {
        return filters(spells)
            .into_iter()
            .map(|(name, spells)| (name, G::CastFromZone { zones, spells }))
            .collect();
    }
    let G::EnterFromZone { objects, from } = what else {
        unreachable!("a source-zone restriction");
    };
    filters(objects)
        .into_iter()
        .map(|(name, objects)| (name, G::EnterFromZone { objects, from }))
        .collect()
}

/// `PlayLandsFrom` accepts only a graveyard and a library: the other one.
fn lands_from_the_other_zone(zone: Zone) -> Neighbours<Governed> {
    let other = if zone == Zone::Library {
        Zone::Graveyard
    } else {
        Zone::Library
    };
    vec![(format!("from {other:?}"), Governed::PlayLandsFrom(other))]
}

#[expect(clippy::too_many_lines, reason = "one arm per kind of rule change")]
fn governed(what: Governed, is_static: bool) -> Neighbours<Governed> {
    use Governed as G;
    match what {
        G::TakeStep(step) => skipped_steps(step),
        G::CastFromZone { .. } | G::EnterFromZone { .. } => zone_governed(what),
        G::CastSpells(filter) => filters(filter)
            .into_iter()
            .map(|(name, f)| (name, G::CastSpells(f)))
            .collect(),
        // The same names, stopped from activating rather than casting.
        G::CastNamed(sources) => vec![(
            "activate named".to_owned(),
            G::ActivateAbilities {
                sources: AbilitySources::Named(sources),
                mana_abilities: false,
            },
        )],
        G::ActivateLoyaltyAbilities(o) => objects_of(o, G::ActivateLoyaltyAbilities),
        G::Block(o) => {
            let mut out = vec![(
                "attack".to_owned(),
                G::Attack {
                    attackers: o,
                    unless_defender_controls: None,
                },
            )];
            out.extend(combat::self_or_attached(o, G::Block));
            out
        }
        // Only one of the two bans.
        G::AttackOrBlock(o) => {
            let mut out = vec![
                ("only can't block".to_owned(), G::Block(o)),
                (
                    "only can't attack".to_owned(),
                    G::Attack {
                        attackers: o,
                        unless_defender_controls: None,
                    },
                ),
            ];
            out.extend(combat::self_or_attached(o, G::AttackOrBlock));
            out
        }
        G::BlockAnyNumber(o) => objects_of(o, G::BlockAnyNumber),
        G::UntapInUntapStep(o) => objects_of(o, G::UntapInUntapStep),
        G::LegendRule(o) => objects_of(o, G::LegendRule),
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
        G::Attack {
            attackers,
            unless_defender_controls,
        } => {
            let mut out = vec![("block".to_owned(), G::Block(attackers))];
            if let Some(filter) = unless_defender_controls {
                out.push((
                    "no exception".to_owned(),
                    G::Attack {
                        attackers,
                        unless_defender_controls: None,
                    },
                ));
                out.extend(filters(filter).into_iter().map(|(name, f)| {
                    (
                        format!("unless defender controls {name}"),
                        G::Attack {
                            attackers,
                            unless_defender_controls: Some(f),
                        },
                    )
                }));
            }
            out.extend(combat::attack_objects(
                attackers,
                unless_defender_controls,
                is_static,
            ));
            out
        }
        G::ActivateAbilities {
            sources,
            mana_abilities,
        } => activate_abilities(sources, mana_abilities),
        G::SpellCap { spells, limit } => spell_cap_neighbours(spells, limit),
        G::SpellCosts { spells, change } => spell_cost_neighbours(spells, change),
        G::AbilityCosts(cost) => ability_cost_neighbours(cost),
        G::AlternativeCost { spells, from, cost } => {
            let mut out: Neighbours<Governed> = filters(spells)
                .into_iter()
                .map(|(name, spells)| (name, G::AlternativeCost { spells, from, cost }))
                .collect();
            let from = if from.is_some() {
                None
            } else {
                Some(Zone::Hand)
            };
            out.push((
                format!("from {from:?}"),
                G::AlternativeCost { spells, from, cost },
            ));
            out
        }
        // Goaded: only `Effect::Goad` starts it, as the one shared `GOADED`, and that effect's
        // own neighbours change what it goads.
        G::PreventDamage | G::Goaded => Vec::new(),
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
        G::PlayLandsFrom(zone) => lands_from_the_other_zone(zone),
        G::CastFromLibraryTop(filter) => filters(filter)
            .into_iter()
            .map(|(name, f)| (name, G::CastFromLibraryTop(f)))
            .collect(),
        G::Player(changes) => player_rule_neighbours(changes),
        G::MaximumHandSize(vellum_card::HandSize::Plus(n)) => costs::signed(n)
            .map(|n| {
                (
                    format!("adjust hand size by {n}"),
                    G::MaximumHandSize(vellum_card::HandSize::Plus(n)),
                )
            })
            .collect(),
        G::MaximumHandSize(vellum_card::HandSize::Set(n)) => costs::unsigned(n)
            .map(|n| {
                (
                    format!("set hand size to {n}"),
                    G::MaximumHandSize(vellum_card::HandSize::Set(n)),
                )
            })
            .collect(),
        G::SpendAsAnyColor(filter) => filters(filter)
            .into_iter()
            .map(|(name, f)| (name, G::SpendAsAnyColor(f)))
            .collect(),
        // A number of extra land plays of none is refused by the card table.
        G::ExtraLandPlays(n) => costs::unsigned(n)
            .filter(|&n| n > 0)
            .map(|n| (format!("extra land plays {n}"), G::ExtraLandPlays(n)))
            .collect(),
        what @ (G::MustBlock(_)
        | G::MustBeBlocked(_)
        | G::BeBlocked(_)
        | G::BlockedBy { .. }
        | G::BlocksOnly { .. }
        | G::BlocksIfAble { .. }
        | G::AttackDespiteDefender(_)
        | G::AssignsCombatDamage { .. }
        | G::MustAttack(_)
        | G::Alone { .. }
        | G::CombatLimit { .. }
        | G::AttackCost(_)) => combat_neighbours(what, is_static),
    }
}

fn objects_of(objects: Objects, build: impl Fn(Objects) -> Governed) -> Neighbours<Governed> {
    affected(objects)
        .into_iter()
        .map(|(name, objects)| (name, build(objects)))
        .collect()
}

/// The neighbours of a prohibition on activating abilities: mana abilities stopped or not, and
/// of a filter, the same prohibition on other permanents.
fn activate_abilities(sources: AbilitySources, mana_abilities: bool) -> Neighbours<Governed> {
    let mut out = vec![(
        format!("mana abilities {}", !mana_abilities),
        Governed::ActivateAbilities {
            sources,
            mana_abilities: !mana_abilities,
        },
    )];
    if let AbilitySources::Matching(filter) = sources {
        out.extend(filters(filter).into_iter().map(|(name, f)| {
            (
                name,
                Governed::ActivateAbilities {
                    sources: AbilitySources::Matching(f),
                    mana_abilities,
                },
            )
        }));
    }
    out
}
