//! Neighbours of a face's keywords and casting costs.

use vellum_card::{Ability, CastingOption, Cost, Face, Keywords, Node};

use super::{Kind, at, costs, leak_slice, record, with};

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
pub(super) fn neighbours(face: &Face, prefix: &str) -> Vec<(String, Kind, String, Face)> {
    let copy = || with(face, face.abilities, face.grants);
    let mut out = Vec::new();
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
        let ((cost, parts), rebuild): (_, fn(_, _, _) -> CastingOption) = match *option {
            CastingOption::Evoke { cost, parts } => ((cost, parts), |cost, parts, _| {
                CastingOption::Evoke { cost, parts }
            }),
            CastingOption::Alternative { cost, parts, .. } => {
                ((cost, parts), |cost, parts, condition| {
                    CastingOption::Alternative {
                        condition,
                        cost,
                        parts,
                    }
                })
            }
            CastingOption::Escape { cost, parts } => ((cost, parts), |cost, parts, _| {
                CastingOption::Escape { cost, parts }
            }),
            CastingOption::Flashback { cost, parts } => ((cost, parts), |cost, parts, _| {
                CastingOption::Flashback { cost, parts }
            }),
            CastingOption::Morph(cost) => ((cost.mana, cost.parts()), |mana, parts, _| {
                CastingOption::Morph(Cost::of(mana, parts))
            }),
            _ => continue,
        };
        let found = at(&format!("{prefix}{node}"), || costs::parts(parts));
        for (name, changed) in found {
            let mut casting = face.casting.to_vec();
            let condition = match option {
                CastingOption::Alternative { condition, .. } => *condition,
                _ => None,
            };
            casting[index] = rebuild(cost, changed, condition);
            out.push((
                node.clone(),
                Kind::CastingOptionPart,
                name,
                Face {
                    casting: leak_slice(casting),
                    ..copy()
                },
            ));
        }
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

/// Calls `visit` with each node of `face` that [`vellum_card::CardDef::walk`] meets outside its abilities:
/// its cast condition, the conditions of its alternative costs, and the parts of its
/// additional cost and of its casting options.
pub(super) fn face_walk(face: &Face, visit: &mut dyn FnMut(Node<'_>)) {
    if let Some(condition) = face.cast_condition {
        condition.walk(visit);
    }
    for option in face.casting {
        if let vellum_card::CastingOption::Alternative {
            condition: Some(condition),
            ..
        } = option
        {
            condition.walk(visit);
        }
    }
    let options = face.casting.iter().flat_map(|option| option.parts());
    for part in face.additional_cost.iter().chain(options) {
        part.walk(visit);
    }
}
