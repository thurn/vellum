//! Neighbours of a face's keywords and casting costs.

use vellum_card::{Ability, CastingOption, Condition, Cost, CounterKind, Face, Keywords, Node};

use super::{Kind, at, costs, leak, leak_slice, operands, record, with};

/// `face` with its `i`th ability (or granted ability, if `granted`) replaced by `changed`,
/// dropping `Keywords::FLANKING` if the last flanking ability was replaced by a non-flanking one.
pub(super) fn with_ability(face: &Face, granted: bool, i: usize, changed: Ability) -> Face {
    let list = if granted { face.grants } else { face.abilities };
    let mut abilities = list.to_vec();
    abilities[i] = changed;
    let abilities = leak_slice(abilities);
    if granted {
        return with(face, face.abilities, abilities);
    }
    let mut out = with(face, abilities, face.grants);
    if out.keywords.contains(Keywords::FLANKING) && !abilities.iter().any(Ability::is_flanking) {
        out.keywords = out.keywords.minus(Keywords::FLANKING);
    }
    out
}

/// Each neighbour of `face`'s own parts, its nodes recorded as starting with `prefix`.
pub(super) fn neighbours(
    face: &Face,
    prefix: &str,
    valid: &dyn Fn(Face) -> bool,
) -> Vec<(String, Kind, String, Face)> {
    let copy = || with(face, face.abilities, face.grants);
    let mut out = Vec::new();
    if let Some(condition) = face.cast_condition {
        let build = |c| Face {
            cast_condition: Some(leak(c)),
            ..copy()
        };
        out.extend(conditions(
            prefix,
            "cast condition",
            *condition,
            build,
            valid,
        ));
    }
    if let Some(condition) = face.flash_if {
        let build = |c| Face {
            flash_if: Some(leak(c)),
            ..copy()
        };
        out.extend(conditions(
            prefix,
            "flash condition",
            *condition,
            build,
            valid,
        ));
    }
    for (index, option) in face.casting.iter().enumerate() {
        let node = format!("casting option {index}");
        let mut remaining = face.casting.to_vec();
        remaining.remove(index);
        out.push((
            node.clone(),
            Kind::CastingOption,
            "drop".to_owned(),
            Face {
                casting: leak_slice(remaining),
                ..copy()
            },
        ));
        casting_option_parts(face, index, option, prefix, &node, &mut out);
        alternative_conditions(face, index, option, prefix, &node, valid, &mut out);
        permission_conditions(face, index, prefix, &node, valid, &mut out);
        disguise_reductions(face, index, &node, valid, &mut out);
    }
    if !face.additional_cost.is_empty() {
        out.push((
            "additional cost".to_owned(),
            Kind::AdditionalCost,
            "drop".to_owned(),
            Face {
                additional_cost: &[],
                ..copy()
            },
        ));
        let found = at(&format!("{prefix}additional cost"), || {
            costs::parts(face.additional_cost)
        });
        for (name, parts) in found {
            // Dropping the sole part is the same as dropping the entire additional cost.
            if !parts.is_empty() {
                out.push((
                    "additional cost".to_owned(),
                    Kind::AdditionalCost,
                    name,
                    Face {
                        additional_cost: parts,
                        ..copy()
                    },
                ));
            }
        }
    }
    out.extend(keywords(face, prefix));
    out
}

/// A casting restriction is checked before the choice of costs. An alternative cost
/// checks its condition in its own scope, so rebuild the face before counting either.
fn conditions(
    prefix: &str,
    node: &str,
    condition: Condition,
    build: impl Fn(Condition) -> Face,
    valid: &dyn Fn(Face) -> bool,
) -> Vec<(String, Kind, String, Face)> {
    at(&format!("{prefix}{node}"), || {
        operands::conditions_matching(condition, &|c| valid(build(c)))
            .into_iter()
            .map(|(name, c)| (node.to_owned(), Kind::AbilityCondition, name, build(c)))
            .collect()
    })
}

/// What a card cast with a permission could enter with in place of a counter of `kind`: no
/// counter, or one of another kind.
fn other_counters(kind: CounterKind) -> [Option<CounterKind>; 2] {
    let other = if kind == CounterKind::PlusOne {
        CounterKind::MinusOne
    } else {
        CounterKind::PlusOne
    };
    [None, Some(other)]
}

/// The other conditions of the permission to cast the card from a graveyard that is the casting
/// option at `index`, if it has one.
fn permission_conditions(
    face: &Face,
    index: usize,
    prefix: &str,
    node: &str,
    valid: &dyn Fn(Face) -> bool,
    out: &mut Vec<(String, Kind, String, Face)>,
) {
    let option = face.casting[index];
    let (true, Some(condition)) = (option.from_graveyard(), option.stated_condition()) else {
        return;
    };
    let build = |c| {
        let mut casting = face.casting.to_vec();
        match &mut casting[index] {
            CastingOption::FromGraveyard { only_if, .. } => *only_if = Some(leak(c)),
            CastingOption::FromGraveyardAltExiled { only_if, .. }
            | CastingOption::FromGraveyardExiled { only_if } => *only_if = leak(c),
            _ => {}
        }
        Face {
            casting: leak_slice(casting),
            ..with(face, face.abilities, face.grants)
        }
    };
    let node = format!("{node}, condition");
    out.extend(conditions(prefix, &node, *condition, build, valid));
}

/// Neighbours of a conditional alternative casting option's condition.
fn alternative_conditions(
    face: &Face,
    index: usize,
    option: &CastingOption,
    prefix: &str,
    node: &str,
    valid: &dyn Fn(Face) -> bool,
    out: &mut Vec<(String, Kind, String, Face)>,
) {
    let (CastingOption::Alternative {
        condition: Some(condition),
        cost,
        parts,
    }
    | CastingOption::AlternativeAsInstant {
        condition: Some(condition),
        cost,
        parts,
    }) = *option
    else {
        return;
    };
    let as_instant = matches!(option, CastingOption::AlternativeAsInstant { .. });
    let build = |c| {
        let mut casting = face.casting.to_vec();
        casting[index] = if as_instant {
            CastingOption::alternative_if_as_instant(leak(c), cost, parts)
        } else {
            CastingOption::alternative_if(leak(c), cost, parts)
        };
        Face {
            casting: leak_slice(casting),
            ..with(face, face.abilities, face.grants)
        }
    };
    let node = format!("{node}, condition");
    out.extend(conditions(prefix, &node, *condition, build, valid));
}

/// The disguise cost at `index` with nothing taken off it, or reduced by another amount.
fn disguise_reductions(
    face: &Face,
    index: usize,
    node: &str,
    valid: &dyn Fn(Face) -> bool,
    out: &mut Vec<(String, Kind, String, Face)>,
) {
    let CastingOption::DisguiseReduced { cost, less } = face.casting[index] else {
        return;
    };
    let build = |option| {
        let mut casting = face.casting.to_vec();
        casting[index] = option;
        Face {
            casting: leak_slice(casting),
            ..with(face, face.abilities, face.grants)
        }
    };
    let mut options = vec![("not reduced".to_owned(), CastingOption::Disguise(cost))];
    let reduced = |less| CastingOption::DisguiseReduced {
        cost,
        less: leak(less),
    };
    let amounts = operands::amounts_matching(*less, &|less| valid(build(reduced(less))));
    options.extend(
        (amounts.into_iter()).map(|(name, less)| (format!("reduced by {name}"), reduced(less))),
    );
    for (name, option) in options {
        out.push((
            node.to_owned(),
            Kind::CastingOptionPart,
            name,
            build(option),
        ));
    }
}

/// The permission to cast the card from a graveyard at `index`, with another counter, or none,
/// on the permanent.
fn other_entering_counters(
    face: &Face,
    index: usize,
    node: &str,
    out: &mut Vec<(String, Kind, String, Face)>,
) {
    let CastingOption::FromGraveyard {
        only_if,
        parts,
        enters_with,
    } = face.casting[index]
    else {
        return;
    };
    for enters_with in enters_with.into_iter().flat_map(other_counters) {
        let mut casting = face.casting.to_vec();
        casting[index] = CastingOption::FromGraveyard {
            only_if,
            parts,
            enters_with,
        };
        out.push((
            node.to_owned(),
            Kind::CastingOptionPart,
            format!("enters with {enters_with:?}"),
            Face {
                casting: leak_slice(casting),
                ..with(face, face.abilities, face.grants)
            },
        ));
    }
}

#[allow(clippy::too_many_lines, reason = "one arm per casting option")]
fn casting_option_parts(
    face: &Face,
    index: usize,
    option: &CastingOption,
    prefix: &str,
    node: &str,
    out: &mut Vec<(String, Kind, String, Face)>,
) {
    let copy = || with(face, face.abilities, face.grants);
    let mut push_parts =
        |parts: &'static [vellum_card::CostPart],
         rebuild: &dyn Fn(&'static [vellum_card::CostPart]) -> CastingOption| {
            let found = at(&format!("{prefix}{node}"), || match option {
                CastingOption::Reduced { .. } => costs::reduced_parts(parts),
                _ => costs::parts(parts),
            });
            for (name, changed) in found {
                let mut casting = face.casting.to_vec();
                casting[index] = rebuild(changed);
                out.push((
                    node.to_owned(),
                    Kind::CastingOptionPart,
                    name,
                    Face {
                        casting: leak_slice(casting),
                        ..copy()
                    },
                ));
            }
        };
    match *option {
        CastingOption::Evoke { cost, parts } => {
            push_parts(parts, &|parts| CastingOption::Evoke { cost, parts });
        }
        CastingOption::Alternative {
            condition,
            cost,
            parts,
        } => {
            push_parts(parts, &|parts| CastingOption::Alternative {
                condition,
                cost,
                parts,
            });
        }
        CastingOption::AlternativeAsInstant {
            condition,
            cost,
            parts,
        } => {
            push_parts(parts, &|parts| CastingOption::AlternativeAsInstant {
                condition,
                cost,
                parts,
            });
        }
        CastingOption::Escape { cost, parts } => {
            push_parts(parts, &|parts| CastingOption::Escape { cost, parts });
        }
        CastingOption::FromGraveyardAlt { cost, parts } => {
            push_parts(parts, &|parts| CastingOption::FromGraveyardAlt {
                cost,
                parts,
            });
        }
        CastingOption::Flashback { cost, parts } => {
            push_parts(parts, &|parts| CastingOption::Flashback { cost, parts });
        }
        CastingOption::FlashbackMinX { cost, min_x, parts } => {
            push_parts(parts, &|parts| CastingOption::FlashbackMinX {
                cost,
                min_x,
                parts,
            });
        }
        CastingOption::FromGraveyard {
            only_if,
            parts,
            enters_with,
        } => {
            push_parts(parts, &|parts| CastingOption::FromGraveyard {
                only_if,
                parts,
                enters_with,
            });
            other_entering_counters(face, index, node, out);
        }
        CastingOption::Blitz { cost, parts } => {
            push_parts(parts, &|parts| CastingOption::Blitz { cost, parts });
        }
        CastingOption::Warp { cost, parts } => {
            push_parts(parts, &|parts| CastingOption::Warp { cost, parts });
        }
        CastingOption::Entwine { cost, parts } => {
            push_parts(parts, &|parts| CastingOption::Entwine { cost, parts });
        }
        CastingOption::KeyedParts { keyword, parts } => {
            push_parts(parts, &|parts| CastingOption::KeyedParts { keyword, parts });
        }
        CastingOption::Additional { cost, parts } => {
            push_parts(parts, &|parts| CastingOption::Additional { cost, parts });
        }
        CastingOption::AdditionalForFlash { cost, parts } => {
            push_parts(parts, &|parts| CastingOption::AdditionalForFlash {
                cost,
                parts,
            });
        }
        // The same cost, which no longer lets the spell be cast at instant speed.
        CastingOption::TeamworkFlash(n) => {
            record_fixed_option_parts(&format!("{prefix}{node}"), option.parts());
            let mut casting = face.casting.to_vec();
            casting[index] = CastingOption::Teamwork(n);
            out.push((
                node.to_owned(),
                Kind::CastingOptionPart,
                "without flash".to_owned(),
                Face {
                    casting: leak_slice(casting),
                    ..copy()
                },
            ));
        }
        // No flash at all, and flash that costs no sacrifice.
        CastingOption::FlashUntilCleanup => {
            record_fixed_option_parts(&format!("{prefix}{node}"), option.parts());
            let mut casting = face.casting.to_vec();
            casting.remove(index);
            let casting = leak_slice(casting);
            for (name, keywords) in [
                ("without flash", face.keywords),
                (
                    "without the sacrifice",
                    face.keywords.union(Keywords::FLASH),
                ),
            ] {
                out.push((
                    node.to_owned(),
                    Kind::CastingOptionPart,
                    name.to_owned(),
                    Face {
                        casting,
                        keywords,
                        ..copy()
                    },
                ));
            }
        }
        CastingOption::Morph(cost) => {
            push_parts(cost.parts(), &|parts| {
                CastingOption::Morph(Cost::of(cost.mana, parts))
            });
        }
        CastingOption::Kicker { cost, min_x, parts } => {
            push_parts(parts, &|parts| CastingOption::Kicker { cost, min_x, parts });
        }
        CastingOption::Reduced {
            keyword,
            cost,
            parts,
        } => {
            push_parts(parts, &|parts| CastingOption::Reduced {
                keyword,
                cost,
                parts,
            });
        }
        _ => record_fixed_option_parts(&format!("{prefix}{node}"), option.parts()),
    }
}

/// Each keyword of `face` dropped.
fn keywords(face: &Face, prefix: &str) -> Vec<(String, Kind, String, Face)> {
    let mut out = Vec::new();
    for &(bit, name) in Keywords::NAMED {
        if face.keywords.contains(bit) {
            record(
                &format!("{prefix}keyword"),
                || format!("Keyword::{name}"),
                1,
            );
            let abilities = if bit == Keywords::FLANKING {
                leak_slice(
                    face.abilities
                        .iter()
                        .copied()
                        .filter(|ability| !ability.is_flanking())
                        .collect(),
                )
            } else {
                face.abilities
            };
            out.push((
                "keyword".to_owned(),
                Kind::Keyword,
                format!("drop {name}"),
                Face {
                    keywords: face.keywords.minus(bit),
                    ..with(face, abilities, face.grants)
                },
            ));
        }
    }
    out
}

/// Records single-occurrence coverage for the fixed cost parts of a keyword casting option
/// (such as `Casualty`, `Bargain`, `Conspire`, `Retrace`, or `Evidence`) that has no
/// editable `CostPart` or `Filter` field and is already exercised by dropping the option.
fn record_fixed_option_parts(node: &str, parts: &[vellum_card::CostPart]) {
    for part in parts {
        part.walk(&mut |walked| {
            record(node, || super::node_what(walked), 1);
        });
    }
}

/// Calls `visit` with each node of `face` that [`vellum_card::CardDef::walk`] meets outside its abilities:
/// its cast and flash conditions, the conditions of its alternative costs, and the parts of its
/// additional cost and of its casting options.
pub(super) fn face_walk(face: &Face, visit: &mut dyn FnMut(Node<'_>)) {
    for condition in [face.cast_condition, face.flash_if].into_iter().flatten() {
        condition.walk(visit);
    }
    for option in face.casting {
        if let Some(condition) = option.stated_condition() {
            condition.walk(visit);
        }
    }
    let options = face.casting.iter().flat_map(|option| option.parts());
    for part in face.additional_cost.iter().chain(options) {
        part.walk(visit);
    }
}
