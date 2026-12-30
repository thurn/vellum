//! Neighbours of filters in targets, continuous effects, object sets and trigger subjects.
//!
//! Each leaf of a compound filter (`All`, `AnyOf`, `Not`) is substituted one at a time while
//! keeping the rest of the filter intact, and each occurrence records its own site with the
//! number of valid mutants that change that exact occurrence. `Filter::Any` narrows only where
//! a legal object in the filter's zone can distinguish it.

use std::cell::Cell;
use vellum_card::{CastNumber, PerPlayer};

use vellum_card::words::{SubtypeWord, Words};
use vellum_card::{
    Ability, CombatSide, Comparison, CounterKind, Filter, Keywords, Players, Recipients, StatValue,
    Subtype, Supertypes, TargetKind, TargetSpec, TriggerEvent, Types, Zone,
};

mod colors;
mod compound;
mod met;
mod subject;
use colors::{color_parts, symbol_parts};
use compound::{compound_parts, not_parts, shared_parts};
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

/// Where a filter is evaluated, so [`Filter::Any`] narrows only where a legal object can tell.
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
                | TriggerEvent::BecomesBlockedByAtLeast(_)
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

/// `spec` without each thing it says of its targets together, or without its needed cost.
#[allow(clippy::too_many_lines, reason = "an entry for each such thing")]
fn loosened(spec: &TargetSpec) -> [Option<(&'static str, TargetSpec)>; 15] {
    [
        (spec.sharing.is_some()).then_some((
            "sharing nothing",
            TargetSpec {
                sharing: None,
                ..*spec
            },
        )),
        spec.no_shared_type.then_some((
            "sharing anything",
            TargetSpec {
                no_shared_type: false,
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
        (spec.shares_card_type_with.is_some() || spec.shares_card_type_with_that).then_some((
            "of any card type",
            TargetSpec {
                shares_card_type_with: None,
                shares_card_type_with_that: false,
                ..*spec
            },
        )),
        spec.at_most_target.is_some().then_some((
            "compared with no other target",
            TargetSpec {
                at_most_target: None,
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
        matches!(
            spec.per,
            PerPlayer::All | PerPlayer::PoisonedOpponents(_) | PerPlayer::Graveyard
        )
        .then_some((
            "one for each opponent",
            TargetSpec {
                per: PerPlayer::Opponent,
                ..*spec
            },
        )),
    ]
}

/// Changes one target of an ability or mode, counting only neighbours whose definition is valid.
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

/// The narrower filters of the target `spec`, at `node`, with a site recorded for each part of its
/// filter. The site of the filter itself is the caller's, which adds its other neighbours to these.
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

/// [`filters_in`], keeping and counting only what makes an outer filter that passes `valid`.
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

/// One-at-a-time substitutions for `filter` whose rebuilt outer filter satisfies `valid`, with a
/// site recorded for each inner part but not for `filter` itself.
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
        | Filter::ControlledByDealtCombatDamageBy { .. }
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
        _ => {}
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
        Filter::ManaCostHasColor(words) => symbol_parts(words),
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
        Filter::AttackingYouOrYourPlaneswalkers | Filter::AttackingAlone => {
            vec![("filter attacking anyone".to_owned(), Filter::Attacking)]
        }
        Filter::Modified | Filter::Equipped | Filter::Multicolored | Filter::ColorCount(_) => {
            modified::swaps(filter)
        }
        // Damage dealt to it by anything, and not by this creature alone.
        Filter::DealtDamageByThisThisTurn | Filter::DealtNoncombatDamageThisTurn => {
            modified::any_damage()
        }
        // Entered in this turn alone.
        Filter::EnteredSinceYourLastTurnEnded => {
            vec![(
                "filter entered this turn".to_owned(),
                Filter::EnteredThisTurn,
            )]
        }
        Filter::PutPlusOneCounterOnThisTurn => modified::any_counter(),
        // Blocking still.
        Filter::BlockedThisTurn => vec![("filter blocking".to_owned(), Filter::Blocking)],
        // Put there at any time in the turn, discarded or not.
        Filter::PutIntoGraveyardThisCombat
        | Filter::DiscardedByYouThisTurn
        | Filter::GraveArrival(_) => vec![(
            "put there this turn".to_owned(),
            Filter::PutIntoGraveyardThisTurn { from: None },
        )],
        // Put there from anywhere, or from the battlefield alone.
        Filter::PutIntoGraveyardThisTurn { from } => {
            let from = if from.is_some() {
                None
            } else {
                Some(Zone::Battlefield)
            };
            vec![(
                format!("put there from {from:?}"),
                Filter::PutIntoGraveyardThisTurn { from },
            )]
        }
        Filter::Tapped
        | Filter::Token
        | Filter::EnteredThisTurn
        | Filter::DealtDamageThisTurn
        | Filter::WasCast
        | Filter::RepresentedByCard
        | Filter::HasDealtDamage
        | Filter::HasDealtCombatDamage
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::DealtDamageByMatchingThisTurn(_)
        | Filter::ControlledByDealtCombatDamageBy { .. }
        | Filter::BlockedOrBlockedByMatchingThisTurn(_)
        | Filter::DealtCombatDamageToYouThisTurn
        | Filter::DealtDamageToYouThisTurn
        | Filter::EnteredUnderYouThisTurn
        | Filter::PutCounterOnThisTurn
        | Filter::AttackedThisCombat
        | Filter::EnlistedThisCombat
        | Filter::ActivatedThisTurn
        | Filter::AttackedThisTurn
        | Filter::AttackedOrBlockedSinceYourLastUpkeep
        | Filter::FaceDown
        | Filter::Transformed
        | Filter::Nameless
        | Filter::HasWarp
        | Filter::HasForetell
        | Filter::HasKicker
        | Filter::HasCycling
        | Filter::HasMorph
        | Filter::HasAwaken
        | Filter::HasMutate
        | Filter::HasAdventure
        | Filter::EnchantsCreature
        | Filter::DoubleFaced
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::Suspended
        | Filter::Goaded
        | Filter::Renowned
        | Filter::Suspected
        | Filter::Prepared
        | Filter::Saddled
        | Filter::CrewedByThisThisTurn
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::CrewedThisThisTurn
        | Filter::Greatest(..)
        | Filter::SameNameAsSpellCastThisTurn
        | Filter::GreatestOfController(..)
        | Filter::LeastOfController(..)
        | Filter::Least(..)
        | Filter::Unpaired
        | Filter::OwnedByController
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::HasTapAbility
        | Filter::SharesColorWithLibraryTop
        | Filter::HasManaAbility
        | Filter::CouldProduceColorless
        | Filter::WithToxic
        | Filter::NoAbilities
        | Filter::WithCounter(None)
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
        // The spell before it, if there is one, or the one after it.
        Filter::SpellCastOrdinalThisTurn(number) => {
            let n = number.number();
            [n.saturating_sub(1), n.saturating_add(1)]
                .into_iter()
                .filter(|&other| other > 0 && other != n)
                .map(|other| {
                    let changed = match number {
                        CastNumber::ByCaster(_) => CastNumber::ByCaster(other),
                        CastNumber::ByCasterPaidFrom(_, subtype) => {
                            CastNumber::ByCasterPaidFrom(other, subtype)
                        }
                        _ => CastNumber::InTurn(other),
                    };
                    (
                        format!("spell {other} of the turn"),
                        Filter::SpellCastOrdinalThisTurn(changed),
                    )
                })
                .collect()
        }
        // Attached to anything else, or to nothing.
        Filter::AttachedTo(_) | Filter::AttachedToPlayer(_) => {
            vec![("not attached to it".to_owned(), Filter::Not(leak(filter)))]
        }
        Filter::Enchanted { ours } => vec![(
            format!("enchanted ours {}", !ours),
            Filter::Enchanted { ours: !ours },
        )],
        // With any Aura attached, the source among them.
        Filter::EnchantedByAnother => vec![(
            "enchanted by any Aura".to_owned(),
            Filter::Enchanted { ours: false },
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
        // One counter fewer, and one more.
        Filter::CountersAtLeast(kind, n) => [n.saturating_sub(1), n.saturating_add(1)]
            .into_iter()
            .filter(|&other| other > 0 && other != n)
            .map(|other| {
                let changed = Filter::CountersAtLeast(kind, other);
                (format!("with {other} or more {kind:?} counters"), changed)
            })
            .collect(),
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
        // One quality alone, and none of them.
        Filter::SharesOneOf(qualities, with) => shared_parts(filter, qualities, with),
        // Shares none of them.
        Filter::SharesCardTypeWith(_)
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::SharesColorWithObjects(_) => {
            vec![("shares no type".to_owned(), Filter::Not(leak(filter)))]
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
    // Odd and even are each other's neighbours, and neither is a number that a comparison orders.
    if value.is_parity() {
        let other = if value == StatValue::Odd {
            StatValue::Even
        } else {
            StatValue::Odd
        };
        return vec![(
            format!("filter stat {other:?}"),
            Filter::Stat {
                stat,
                cmp,
                value: other,
            },
        )];
    }
    let is_amount = matches!(value, StatValue::Amount(_));
    // Effect filters refuse `MoreThan`/`Equal` of `StatValue::Amount`: use `AtLeast`/`LessThan`.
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
