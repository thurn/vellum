//! Neighbours of filters in targets, continuous effects, object sets and trigger subjects.
//!
//! Each leaf of a compound filter (`All`, `AnyOf`, `Not`) is substituted one at a time while
//! keeping the rest of the filter intact, and each occurrence records its own site with the
//! number of valid mutants that change that exact occurrence. `Filter::Any` narrows only where
//! a legal object in the filter's zone can distinguish it.

use std::cell::Cell;
use vellum_card::PerPlayer;

use vellum_card::words::{ColorWords, SubtypeWord, Words};
use vellum_card::{
    Ability, Colors, CombatSide, Comparison, CounterKind, Filter, Keywords, Players, Recipients,
    StatValue, Subtype, Supertypes, TargetKind, TargetSpec, TriggerEvent, Types, Zone,
};

mod met;
mod subject;
pub(super) use subject::subject_only_flips;

use super::{
    Neighbours, at, leak, leak_slice, modified, operands, record, roles, shared_names, what,
};

thread_local! {
    /// The targets of the ability whose neighbours are being made, for a helper such as
    /// `operands::objects` that is given "target 0" but not what the ability targets.
    static TARGETS: Cell<&'static [TargetSpec]> = const { Cell::new(&[]) };
}

/// Runs `f` with `targets` as the targets of the ability whose neighbours it makes.
pub(super) fn targeting<R>(targets: &'static [TargetSpec], f: impl FnOnce() -> R) -> R {
    let outer = TARGETS.replace(targets);
    let out = f();
    TARGETS.set(outer);
    out
}

/// The targets of the ability whose neighbours are being made ([`targeting`]).
pub(super) fn targets() -> &'static [TargetSpec] {
    TARGETS.get()
}

/// Where a filter is evaluated, so [`Filter::Any`] narrows only where a legal object can
/// distinguish it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scope {
    Battlefield,
    Stack,
    TriggerStack,
    Attackers,
    Card,
    Target(TargetKind),
    Fixed,
}

impl Scope {
    /// The scope for a filter over objects in `zone`.
    pub(super) fn for_zone(zone: Zone) -> Self {
        match zone {
            Zone::Battlefield => Self::Battlefield,
            Zone::Stack => Self::Stack,
            _ => Self::Card,
        }
    }

    /// The scope for a trigger subject's filter.
    fn for_trigger(event: TriggerEvent) -> Self {
        if event.is_cast() {
            Self::TriggerStack
        } else if matches!(event, TriggerEvent::PlayerAttacks(_)) {
            Self::Attackers
        } else if matches!(
            event,
            TriggerEvent::Attacks
                | TriggerEvent::AttacksBattle
                | TriggerEvent::Blocks { .. }
                | TriggerEvent::BecomesBlocked { .. }
                | TriggerEvent::AttacksAndIsntBlocked
                | TriggerEvent::AttacksWith(_)
        ) {
            Self::Fixed
        } else {
            Self::Battlefield
        }
    }

    fn narrow_any(self) -> Neighbours<Filter> {
        match self {
            Self::Target(TargetKind::Player) => vec![(
                "target opponent".to_owned(),
                Filter::Whose(&Players::EachOpponent),
            )],
            // An ability on the stack has no characteristics the filter of a card could name.
            Self::Target(kind) if kind.abilities().is_some() && !kind.spells() => Vec::new(),
            // Combat events already restrict the subject to creatures, so narrow with a
            // card type ordinary attackers and blockers do not share.
            Self::Attackers | Self::Fixed => vec![(
                "filter artifacts".to_owned(),
                Filter::Types(Types::ARTIFACT),
            )],
            Self::Battlefield | Self::Stack | Self::TriggerStack | Self::Card | Self::Target(_) => {
                vec![(
                    "filter creatures".to_owned(),
                    Filter::Types(Types::CREATURE),
                )]
            }
        }
    }
}

/// `spec` without each thing it says of its targets together, or without the cost it needs, each
/// dropped alone.
fn loosened(spec: &TargetSpec) -> [Option<(&'static str, TargetSpec)>; 12] {
    [
        (spec.sharing.is_some()).then_some((
            "sharing nothing",
            TargetSpec {
                sharing: None,
                ..*spec
            },
        )),
        (spec.total.is_some()).then_some((
            "with any total",
            TargetSpec {
                total: None,
                ..*spec
            },
        )),
        (spec.different.is_some()).then_some((
            "not different",
            TargetSpec {
                different: None,
                ..*spec
            },
        )),
        (spec.if_paid.is_some()).then_some((
            "whatever was paid",
            TargetSpec {
                if_paid: None,
                ..*spec
            },
        )),
        (spec.unless_paid.is_some()).then_some((
            "whatever was paid",
            TargetSpec {
                unless_paid: None,
                ..*spec
            },
        )),
        spec.other_than_that.then_some((
            "that one too",
            TargetSpec {
                other_than_that: false,
                ..*spec
            },
        )),
        spec.same_owner.then_some((
            "from any graveyards",
            TargetSpec {
                same_owner: false,
                ..*spec
            },
        )),
        spec.owned_by_target.is_some().then_some((
            "from any graveyard",
            TargetSpec {
                owned_by_target: None,
                ..*spec
            },
        )),
        spec.attached_to_target.is_some().then_some((
            "attached to anything",
            TargetSpec {
                attached_to_target: None,
                ..*spec
            },
        )),
        spec.controlled_by_target.is_some().then_some((
            "controlled by anyone",
            TargetSpec {
                controlled_by_target: None,
                ..*spec
            },
        )),
        (spec.per != PerPlayer::No).then_some((
            "not one for each player",
            TargetSpec {
                per: PerPlayer::No,
                ..*spec
            },
        )),
        (spec.per == PerPlayer::All).then_some((
            "one for each opponent only",
            TargetSpec {
                per: PerPlayer::Opponent,
                ..*spec
            },
        )),
    ]
}

/// Change one target of an ability or mode. Check the rebuilt definition before
/// counting a neighbour for any part of a compound filter.
pub(super) fn target_neighbours(
    targets: &'static [TargetSpec],
    at: &str,
    rebuild: impl Fn(&'static [TargetSpec]) -> Ability,
    valid: &super::abilities::Placed,
    out: &mut Vec<(String, super::Kind, String, Ability)>,
) {
    for (j, spec) in targets.iter().enumerate() {
        let node = format!("{at}, target {j}");
        let replace = |changed| {
            let mut specs = targets.to_vec();
            specs[j] = changed;
            rebuild(leak_slice(specs))
        };
        let fixed_ability_filter = spec.kind.abilities().is_some()
            && !matches!(spec.kind, TargetKind::SpellOrTriggeredAbility)
            && matches!(spec.filter, Filter::Any);
        let flips = filters(spec, &node, &|filter| {
            valid(replace(TargetSpec { filter, ..*spec })).is_ok()
        });
        let count = flips.len();
        if fixed_ability_filter && count == 0 {
            record(
                &node,
                || what("Filter", &spec.filter),
                roles::Coverage::FixedSubject,
            );
        } else {
            record(&node, || what("Filter", &spec.filter), count);
        }
        for (name, filter) in flips {
            out.push((
                format!("{node} filter"),
                super::Kind::TargetFilter,
                name,
                replace(TargetSpec { filter, ..*spec }),
            ));
        }
        let optional = (spec.minimum == 0)
            .then(|| {
                // "Up to X targets" for "X targets".
                if spec.exactly_x {
                    return replace(TargetSpec {
                        exactly_x: false,
                        ..TargetSpec::up_to_x(spec.kind, spec.filter)
                    });
                }
                replace(TargetSpec {
                    optional: !spec.optional,
                    ..*spec
                })
            })
            .filter(|changed| !super::recording() || valid(*changed).is_ok());
        let apart = loosened(spec).into_iter().flatten();
        record(
            &node,
            || what("TargetSpec", spec),
            count + usize::from(optional.is_some()) + apart.clone().count(),
        );
        out.extend(apart.map(|(name, changed)| {
            (
                node.clone(),
                super::Kind::TargetFilter,
                name.to_owned(),
                replace(changed),
            )
        }));
        if let Some(changed) = optional {
            out.push((
                node,
                super::Kind::TargetOptional,
                if spec.optional {
                    "required"
                } else {
                    "optional"
                }
                .to_owned(),
                changed,
            ));
        }
    }
}

/// The narrower filters of the target `spec`, at `node`, with a site recorded for each part of
/// its filter. The site of the filter itself is the caller's, which adds its other neighbours
/// to these.
pub(super) fn filters(
    spec: &TargetSpec,
    node: &str,
    valid: &dyn Fn(Filter) -> bool,
) -> Neighbours<Filter> {
    let scope = Scope::Target(spec.kind);
    at(node, || match spec.kind {
        // An ability on the stack has no characteristics the filter of a card could name.
        kind if kind.abilities().is_some() && !kind.spells() => Vec::new(),
        _ => parts_with(spec.filter, scope, node, &|f| f, valid),
    })
}

/// One-at-a-time substitutions for `filter` in `scope`, recording sites for every inner
/// filter and operand node, but not for `filter` itself.
pub(super) fn parts_in(filter: Filter, scope: Scope) -> Neighbours<Filter> {
    let node = super::current_node();
    parts_with(filter, scope, &node, &|f| f, &|_| true)
}

/// One-at-a-time substitutions for `filter` in `scope`, recording a site for `filter` itself
/// and for every inner filter and operand node.
pub(super) fn filters_in(filter: Filter, scope: Scope) -> Neighbours<Filter> {
    filters_matching(filter, scope, &|_| true)
}

/// [`filters_in`], keeping and counting only substitutions whose rebuilt outer filter passes
/// `valid`.
pub(super) fn filters_matching(
    filter: Filter,
    scope: Scope,
    valid: &dyn Fn(Filter) -> bool,
) -> Neighbours<Filter> {
    let node = super::current_node();
    let found = parts_with(filter, scope, &node, &|f| f, valid);
    record(&node, || what("Filter", &filter), found.len());
    found
}

/// One-at-a-time substitutions for `filter`, recording a site for each inner part (not for
/// `filter` itself). Only candidates whose rebuilt outer filter satisfies `valid` are returned
/// and counted.
fn parts_with(
    filter: Filter,
    scope: Scope,
    node: &str,
    rebuild: &dyn Fn(Filter) -> Filter,
    valid: &dyn Fn(Filter) -> bool,
) -> Neighbours<Filter> {
    match filter {
        Filter::All(parts) | Filter::AnyOf(parts) => compound_parts(
            parts,
            matches!(filter, Filter::AnyOf(_)),
            scope,
            node,
            rebuild,
            valid,
        ),
        Filter::Not(inner) => not_parts(inner, scope, node, rebuild, valid),
        Filter::Whose(who) => {
            operands::chooser_matching(*who, &|p| valid(rebuild(Filter::Whose(leak(p)))))
                .into_iter()
                .map(|(name, who)| (name, Filter::Whose(leak(who))))
                .collect()
        }
        Filter::Owned(who) => {
            operands::chooser_matching(*who, &|p| valid(rebuild(Filter::Owned(leak(p)))))
                .into_iter()
                .map(|(name, who)| (name, Filter::Owned(leak(who))))
                .collect()
        }
        // Attacking other players, or anyone or anything.
        Filter::AttackingPlayer(who) => {
            let swap = |p| valid(rebuild(Filter::AttackingPlayer(leak(p))));
            operands::chooser_matching(*who, &swap)
                .into_iter()
                .map(|(name, who)| (name, Filter::AttackingPlayer(leak(who))))
                .chain([("filter attacking anyone".to_owned(), Filter::Attacking)])
                .collect()
        }
        // Protected by other players, or by anyone.
        Filter::ProtectedBy(who) => {
            let swap = |p| valid(rebuild(Filter::ProtectedBy(leak(p))));
            operands::chooser_matching(*who, &swap)
                .into_iter()
                .map(|(name, who)| (name, Filter::ProtectedBy(leak(who))))
                .collect()
        }
        Filter::RingBearer(who) => {
            operands::chooser_matching(*who, &|p| valid(rebuild(Filter::RingBearer(leak(p)))))
                .into_iter()
                .map(|(name, who)| (name, Filter::RingBearer(leak(who))))
                .collect()
        }
        Filter::Targets { what, only } => targets_filter_parts(what, only, scope, rebuild, valid),
        Filter::SharesNameWithAnother(other) => shared_names::parts(other, rebuild, valid),
        Filter::EquippedWith(equipment) => modified::equipment_parts(equipment, rebuild, valid),
        Filter::DealtDamageByMatchingThisTurn(_)
        | Filter::BlockedOrBlockedByMatchingThisTurn(_) => met::parts(filter, rebuild, valid),
        _ => leaf_parts(filter, scope)
            .into_iter()
            .filter(|(_, changed)| valid(rebuild(*changed)))
            .collect(),
    }
}

fn targets_filter_parts(
    what: &'static Recipients,
    only: bool,
    scope: Scope,
    rebuild: &dyn Fn(Filter) -> Filter,
    valid: &dyn Fn(Filter) -> bool,
) -> Neighbours<Filter> {
    let mut out = Vec::new();
    if only || matches!(scope, Scope::Target(_) | Scope::TriggerStack) {
        let flipped = Filter::Targets { what, only: !only };
        if valid(rebuild(flipped)) {
            out.push((format!("targets only {}", !only), flipped));
        }
    }
    let with_what = |changed: Recipients| Filter::Targets {
        what: leak(changed),
        only,
    };
    match *what {
        Recipients::Permanents(objects) => {
            out.extend(
                operands::objects_matching(objects, &|o| {
                    valid(rebuild(with_what(Recipients::Permanents(o))))
                })
                .into_iter()
                .map(|(name, o)| (name, with_what(Recipients::Permanents(o)))),
            );
        }
        Recipients::Players(who) => {
            out.extend(
                operands::chooser_matching(who, &|p| {
                    valid(rebuild(with_what(Recipients::Players(p))))
                })
                .into_iter()
                .map(|(name, p)| (name, with_what(Recipients::Players(p)))),
            );
        }
        Recipients::Both(who, objects) => {
            out.extend(
                operands::chooser_matching(who, &|p| {
                    valid(rebuild(with_what(Recipients::Both(p, objects))))
                })
                .into_iter()
                .map(|(name, p)| (name, with_what(Recipients::Both(p, objects)))),
            );
            out.extend(
                operands::objects_matching(objects, &|o| {
                    valid(rebuild(with_what(Recipients::Both(who, o))))
                })
                .into_iter()
                .map(|(name, o)| (name, with_what(Recipients::Both(who, o)))),
            );
        }
        // The definition check refuses it in this filter.
        Recipients::PlayersWho(..) => {}
    }
    out
}

/// Candidate substitutions for a non-compound, non-player filter leaf.
#[allow(clippy::too_many_lines, reason = "one arm per filter")]
fn leaf_parts(filter: Filter, scope: Scope) -> Neighbours<Filter> {
    match filter {
        Filter::Any => scope.narrow_any(),
        // "Artifact" for a type set that holds "creature", and "creature" for one that does
        // not, so that an object of the card's type is excluded by the neighbour.
        Filter::Types(types) => {
            let other = if types.contains(Types::CREATURE) {
                Types::ARTIFACT
            } else {
                Types::CREATURE
            };
            vec![(format!("filter types {other:?}"), Filter::Types(other))]
        }
        Filter::Supertypes(supertypes) => {
            let other = if supertypes.contains(Supertypes::LEGENDARY) {
                Supertypes::SNOW
            } else {
                Supertypes::LEGENDARY
            };
            vec![(
                format!("filter supertypes {other:?}"),
                Filter::Supertypes(other),
            )]
        }
        // Each of its three parts dropped (see CR 700.6).
        Filter::Historic => (0..Filter::HISTORIC_PARTS.len())
            .map(|dropped| {
                let mut parts = Filter::HISTORIC_PARTS.to_vec();
                let part = parts.remove(dropped);
                (
                    format!("historic without {part:?}"),
                    Filter::AnyOf(leak_slice(parts)),
                )
            })
            .collect(),
        Filter::SubtypeWord(word) => subtype_parts(word),
        Filter::ColorWords(words) => color_parts(words),
        Filter::Colorless => vec![("filter colored".to_owned(), Filter::Colored)],
        Filter::Colored | Filter::SharesColorWithThis => {
            vec![("filter colorless".to_owned(), Filter::Colorless)]
        }
        Filter::Keywords(keywords) => keyword_parts(keywords),
        Filter::Stat { stat, cmp, value } => stat_parts(stat, cmp, value),
        Filter::Named(_) => vec![(
            "filter creatures".to_owned(),
            Filter::Types(Types::CREATURE),
        )],
        Filter::Attacking | Filter::Blocking | Filter::Blocked | Filter::Unblocked => {
            role_parts(filter, scope)
        }
        // Attacking anyone, or a player or planeswalker of anyone's.
        Filter::AttackingYouOrYourPlaneswalkers => {
            vec![("filter attacking anyone".to_owned(), Filter::Attacking)]
        }
        Filter::Modified | Filter::Equipped | Filter::Multicolored | Filter::ColorCount(_) => {
            modified::swaps(filter)
        }
        // Damage dealt to it by anything, and not by this creature alone.
        Filter::DealtDamageByThisThisTurn => vec![(
            "dealt damage by anything".to_owned(),
            Filter::DealtDamageThisTurn,
        )],
        Filter::Tapped
        | Filter::Token
        | Filter::EnteredThisTurn
        | Filter::PutIntoGraveyardThisTurn
        | Filter::DealtDamageThisTurn
        | Filter::HasDealtDamage
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::DealtDamageByMatchingThisTurn(_)
        | Filter::BlockedOrBlockedByMatchingThisTurn(_)
        | Filter::DealtCombatDamageToYouThisTurn
        | Filter::AttackedThisCombat
        | Filter::ActivatedThisTurn
        | Filter::AttackedThisTurn
        | Filter::FaceDown
        | Filter::Transformed
        | Filter::Nameless
        | Filter::HasWarp
        | Filter::HasAdventure
        | Filter::DoubleFaced
        | Filter::Warped
        | Filter::Renowned
        | Filter::Suspected
        | Filter::Saddled
        | Filter::CrewedByThisThisTurn
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::GreatestOfController(..)
        | Filter::LeastOfController(..)
        | Filter::Unpaired
        | Filter::OwnedByController
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::NoAbilities
        | Filter::Commander => vec![(format!("not {filter:?}"), Filter::Not(leak(filter)))],
        // The other side of the block, one side of two, or a block with anything.
        Filter::InCombatWith(side, objects) => {
            let sides: &[CombatSide] = match side {
                CombatSide::Blocking => &[CombatSide::BlockedBy],
                CombatSide::BlockedBy => &[CombatSide::Blocking],
                CombatSide::Either => &[CombatSide::Blocking, CombatSide::BlockedBy],
            };
            let anyone = match side {
                CombatSide::Blocking => Some(Filter::Blocking),
                CombatSide::BlockedBy => Some(Filter::Blocked),
                CombatSide::Either => None,
            };
            (sides.iter())
                .map(|&side| (format!("{side:?} it"), Filter::InCombatWith(side, objects)))
                .chain(anyone.map(|role| (format!("{role:?} anything"), role)))
                .collect()
        }
        // Attached to anything else, or to nothing.
        Filter::AttachedTo(_) => vec![("not attached to it".to_owned(), Filter::Not(leak(filter)))],
        Filter::Enchanted { ours } => vec![(
            format!("enchanted ours {}", !ours),
            Filter::Enchanted { ours: !ours },
        )],
        Filter::EnchantedByYou => [false, true]
            .into_iter()
            .map(|ours| (format!("enchanted ours {ours}"), Filter::Enchanted { ours }))
            .collect(),
        Filter::WithCounter(Some(kind)) => {
            let other = if kind == CounterKind::PlusOne {
                CounterKind::MinusOne
            } else {
                CounterKind::PlusOne
            };
            vec![(
                format!("with counter {other:?}"),
                Filter::WithCounter(Some(other)),
            )]
        }
        Filter::WithCounter(None) => vec![(
            "not with counter".to_owned(),
            Filter::Not(leak(Filter::WithCounter(None))),
        )],
        Filter::Chosen(kind) => vec![(
            format!("not chosen {kind:?}"),
            Filter::Not(leak(Filter::Chosen(kind))),
        )],
        Filter::ChosenNumberIs(stats) => {
            let mut out = vec![(
                "not chosen number".to_owned(),
                Filter::Not(leak(Filter::ChosenNumberIs(stats))),
            )];
            if stats.len() > 1 {
                for i in 0..stats.len() {
                    let mut rest = stats.to_vec();
                    let dropped = rest.remove(i);
                    let rest: &'static [vellum_card::Stat] = Box::leak(rest.into_boxed_slice());
                    out.push((format!("without {dropped:?}"), Filter::ChosenNumberIs(rest)));
                }
            }
            out
        }
        // Shares none of them.
        Filter::SharesCardTypeWith(_) => {
            vec![("shares no card type".to_owned(), Filter::Not(leak(filter)))]
        }
        Filter::SharesCreatureTypeWithThis => vec![(
            "filter types Artifact".to_owned(),
            Filter::Types(Types::ARTIFACT),
        )],
        Filter::InZone(zone) => {
            let other = if zone == Zone::Graveyard {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            };
            vec![(format!("in zone {other:?}"), Filter::InZone(other))]
        }
        _ => Vec::new(),
    }
}

fn keyword_parts(keywords: Keywords) -> Neighbours<Filter> {
    let other = if keywords.contains(Keywords::FLYING) {
        Keywords::DEFENDER
    } else {
        Keywords::FLYING
    };
    vec![(
        format!("filter keywords {other:?}"),
        Filter::Keywords(other),
    )]
}

fn subtype_parts(word: SubtypeWord) -> Neighbours<Filter> {
    let other = match word.read(&Words::NONE) {
        Subtype::Island => Subtype::Mountain,
        Subtype::Plains | Subtype::Swamp | Subtype::Mountain | Subtype::Forest => Subtype::Island,
        // A non-creature subtype excludes changelings, which have every creature type.
        Subtype::Aura => Subtype::Equipment,
        _ => Subtype::Aura,
    };
    vec![(
        format!("filter subtype {other:?}"),
        Filter::SubtypeWord(SubtypeWord::new(other)),
    )]
}

fn color_parts(words: ColorWords) -> Neighbours<Filter> {
    let current = words.read(&Words::NONE);
    let other = Colors::EACH
        .into_iter()
        .find(|&color| !current.contains(color))
        .unwrap_or(Colors::WHITE);
    vec![(
        format!("filter colors {other:?}"),
        Filter::ColorWords(ColorWords::new(other)),
    )]
}

fn role_parts(filter: Filter, scope: Scope) -> Neighbours<Filter> {
    if matches!(scope, Scope::Target(_)) {
        return roles::role_swaps(filter);
    }
    let other = match filter {
        Filter::Attacking => Filter::Blocking,
        Filter::Blocking => Filter::Attacking,
        Filter::Blocked => Filter::Unblocked,
        Filter::Unblocked => Filter::Blocked,
        _ => unreachable!(),
    };
    vec![(format!("role {other:?}"), other)]
}

fn stat_parts(stat: vellum_card::Stat, cmp: Comparison, value: StatValue) -> Neighbours<Filter> {
    let is_amount = matches!(value, StatValue::Amount(_));
    // `CardDef::check` rejects `MoreThan` and `Equal` with `StatValue::Amount` in effect
    // filters, so use `AtLeast`/`LessThan` there instead.
    let other = match cmp {
        Comparison::AtLeast => Comparison::LessThan,
        Comparison::AtMost if is_amount => Comparison::AtLeast,
        Comparison::MoreThan => Comparison::AtMost,
        Comparison::LessThan | Comparison::Prime => Comparison::AtLeast,
        Comparison::Equal if is_amount => Comparison::LessThan,
        Comparison::AtMost | Comparison::Equal => Comparison::MoreThan,
    };
    let mut out = vec![(
        format!("filter stat {other:?}"),
        Filter::Stat {
            stat,
            cmp: other,
            value,
        },
    )];
    if let StatValue::XPlus(n) = value {
        let value = n.checked_sub(1).filter(|&n| n > 0);
        for value in [
            value.map_or(StatValue::X, StatValue::XPlus),
            StatValue::XPlus(n.saturating_add(1)),
        ] {
            out.push((
                format!("filter stat {value:?}"),
                Filter::Stat { stat, cmp, value },
            ));
        }
    }
    if let StatValue::Amount(amount) = value {
        out.extend(
            operands::amounts(*amount)
                .into_iter()
                .map(|(name, changed)| {
                    (
                        name,
                        Filter::Stat {
                            stat,
                            cmp,
                            value: StatValue::Amount(leak(changed)),
                        },
                    )
                }),
        );
    }
    out
}

fn compound_parts(
    parts: &'static [Filter],
    any_of: bool,
    scope: Scope,
    node: &str,
    rebuild: &dyn Fn(Filter) -> Filter,
    valid: &dyn Fn(Filter) -> bool,
) -> Neighbours<Filter> {
    let build = |parts: Vec<Filter>| match parts.as_slice() {
        [one] => *one,
        _ if any_of => Filter::AnyOf(leak_slice(parts)),
        _ => Filter::All(leak_slice(parts)),
    };
    let mut out = Vec::new();
    for (i, &part) in parts.iter().enumerate() {
        let drop_part = || {
            if parts.len() <= 1 {
                return None;
            }
            let mut rest = parts.to_vec();
            rest.remove(i);
            let candidate = build(rest);
            valid(rebuild(candidate)).then_some((format!("drop filter part {i}"), candidate))
        };
        let mut dropped = if any_of { drop_part() } else { None };
        let inner_rebuild = |changed: Filter| {
            let mut changed_parts = parts.to_vec();
            changed_parts[i] = changed;
            rebuild(build(changed_parts))
        };
        let inner = parts_with(part, scope, node, &inner_rebuild, valid);
        if !any_of && inner.is_empty() {
            dropped = drop_part();
        }
        record(
            node,
            || what("Filter", &part),
            inner.len() + usize::from(dropped.is_some()),
        );
        if let Some(drop_item) = dropped {
            out.push(drop_item);
        }
        for (name, changed) in inner {
            let mut changed_parts = parts.to_vec();
            changed_parts[i] = changed;
            out.push((format!("filter part {i} {name}"), build(changed_parts)));
        }
    }
    out
}

fn not_parts(
    inner: &'static Filter,
    scope: Scope,
    node: &str,
    rebuild: &dyn Fn(Filter) -> Filter,
    valid: &dyn Fn(Filter) -> bool,
) -> Neighbours<Filter> {
    let mut out = Vec::new();
    if valid(rebuild(*inner)) {
        out.push(("drop not".to_owned(), *inner));
    }
    // On a target filter, narrowing a leaf inside "non-" widens the target filter, so prefer
    // "drop not" when valid; fall back to mutating the inner filter if dropping "not" is rejected.
    if matches!(scope, Scope::Target(_)) && !out.is_empty() {
        inner.walk(&mut |part| {
            record(node, || super::node_what(part), 1);
        });
        return out;
    }
    let inner_rebuild = |changed: Filter| rebuild(Filter::Not(leak(changed)));
    let inner_found: Neighbours<Filter> = parts_with(*inner, scope, node, &inner_rebuild, valid)
        .into_iter()
        .filter(|(_, changed)| !matches!(changed, Filter::Not(n) if *n == inner))
        .collect();
    let inner_count = if inner_found.is_empty() && !out.is_empty() {
        // Dropping "not" directly exercises a simple negated boolean leaf such as "nontoken"
        // (`Not(Token)`), whose only opposite is its unnegated form.
        usize::from(matches!(
            *inner,
            Filter::Tapped
                | Filter::Token
                | Filter::EnteredThisTurn
                | Filter::PutIntoGraveyardThisTurn
                | Filter::DealtDamageThisTurn
                | Filter::HasDealtDamage
                | Filter::DealtDamageAsSourceThisTurn
                | Filter::DealtCombatDamageToYouThisTurn
                | Filter::AttackedThisCombat
                | Filter::ActivatedThisTurn
                | Filter::AttackedThisTurn
                | Filter::FaceDown
                | Filter::Transformed
                | Filter::Nameless
                | Filter::HasWarp
                | Filter::HasAdventure
                | Filter::DoubleFaced
                | Filter::Warped
                | Filter::Renowned
                | Filter::Suspected
                | Filter::Saddled
                | Filter::CrewedByThisThisTurn
                | Filter::CrewedOrSaddledThisThisTurn
                | Filter::DealtDamageByThisThisTurn
                | Filter::GreatestOfController(..)
                | Filter::LeastOfController(..)
                | Filter::SharesNameWithAnother(_)
                | Filter::SharesCreatureTypeWith(_)
                | Filter::SharesColorWith(_)
                | Filter::Unpaired
                | Filter::Commander
                | Filter::WithCounter(None)
                | Filter::Chosen(_)
                | Filter::ChosenNumberIs(_)
        ))
    } else {
        inner_found.len()
    };
    record(node, || what("Filter", inner), inner_count);
    for (name, changed) in inner_found {
        out.push((format!("not {name}"), Filter::Not(leak(changed))));
    }
    out
}
