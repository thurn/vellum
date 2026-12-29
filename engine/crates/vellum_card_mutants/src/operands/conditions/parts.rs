//! Operand-level neighbour builders for compound, comparison, object, and player conditions.

use vellum_card::{Amount, Comparison, Condition, Filter, Objects, Players};

use super::super::super::targets::{self, Scope};
use super::super::super::{Neighbours, leak, noted};
use super::super::{amounts_matching, chooser_matching, objects_matching};
use super::{build_compound, parts_with};

pub(super) fn compound_parts(
    parts: &'static [Condition],
    any: bool,
    rebuild: &dyn Fn(Condition) -> Condition,
    valid: &dyn Fn(Condition) -> bool,
) -> Neighbours<Condition> {
    let mut out = Vec::new();
    for (i, &part) in parts.iter().enumerate() {
        // BeenAttackedThisStep already requires the declare attackers step. Dropping
        // the time restriction would leave the same legal casts, so negate it instead.
        let implied =
            !any && matches!(
                part,
                Condition::During {
                    turn: None,
                    point: vellum_card::TurnPoint::Step(vellum_card::TurnStep::DeclareAttackers),
                }
            ) && parts
                .iter()
                .any(|c| matches!(c, Condition::BeenAttackedThisStep(_)));
        let dropped = if parts.len() > 1 && !implied {
            let mut rest = parts.to_vec();
            rest.remove(i);
            let candidate = build_compound(rest, any);
            valid(rebuild(candidate)).then_some((format!("drop condition {i}"), candidate))
        } else {
            None
        };
        let inner_rebuild = |changed: Condition| {
            let mut changed_parts = parts.to_vec();
            changed_parts[i] = changed;
            rebuild(build_compound(changed_parts, any))
        };
        let mut inner = parts_with(part, &inner_rebuild, valid);
        if dropped.is_none() && inner.is_empty() && !matches!(part, Condition::Not(_)) {
            let negated = Condition::Not(leak(part));
            if valid(inner_rebuild(negated)) {
                inner.push(("condition negated".to_owned(), negated));
            }
        }
        noted(
            "Condition",
            &part,
            inner.len() + usize::from(dropped.is_some()),
        );
        if let Some(item) = dropped {
            out.push(item);
        }
        for (name, changed) in inner {
            let mut changed_parts = parts.to_vec();
            changed_parts[i] = changed;
            out.push((
                format!("condition {i} {name}"),
                build_compound(changed_parts, any),
            ));
        }
    }
    out
}

pub(super) fn compare_parts(
    left: Amount,
    cmp: Comparison,
    right: Amount,
    rebuild: &dyn Fn(Condition) -> Condition,
    valid: &dyn Fn(Condition) -> bool,
) -> Neighbours<Condition> {
    let mut out: Neighbours<Condition> =
        amounts_matching(left, &|a| valid(rebuild(Condition::Compare(a, cmp, right))))
            .into_iter()
            .map(|(name, a)| (name, Condition::Compare(a, cmp, right)))
            .collect();
    // A prime-number test reads no right amount.
    if cmp == Comparison::Prime {
        return out;
    }
    if let (Amount::Tally(_, tally, span), Amount::Fixed(n)) = (left, right)
        && tally.is_flag()
        && let Some(flag) = tally.reads_flag(span, cmp, i64::from(n))
    {
        let (flipped_cmp, flipped_n) = if flag {
            (Comparison::Equal, 0)
        } else {
            (Comparison::AtLeast, 1)
        };
        let flipped = Condition::Compare(left, flipped_cmp, Amount::Fixed(flipped_n));
        let ok = valid(rebuild(flipped));
        noted("Amount", &right, usize::from(ok));
        if ok {
            out.push((format!("flag {}", !flag), flipped));
        }
        return out;
    }
    out.extend(
        amounts_matching(right, &|a| valid(rebuild(Condition::Compare(left, cmp, a))))
            .into_iter()
            .map(|(name, a)| (name, Condition::Compare(left, cmp, a))),
    );
    out
}

pub(super) fn is_parts(
    which: Objects,
    filter: Filter,
    rebuild: &dyn Fn(Condition) -> Condition,
    valid: &dyn Fn(Condition) -> bool,
) -> Neighbours<Condition> {
    let scope = match which {
        Objects::Target(spec) => targets::targets()
            .get(spec.index())
            .map_or(Scope::Battlefield, |t| Scope::Target(t.kind)),
        _ => Scope::Battlefield,
    };
    let mut out: Neighbours<Condition> =
        targets::filters_matching(filter, scope, &|f| valid(rebuild(Condition::Is(which, f))))
            .into_iter()
            .map(|(name, f)| (name, Condition::Is(which, f)))
            .collect();
    out.extend(
        objects_matching(which, &|o| valid(rebuild(Condition::Is(o, filter))))
            .into_iter()
            .map(|(name, o)| (name, Condition::Is(o, filter))),
    );
    out
}

pub(super) fn was_controlled_by_parts(
    which: Objects,
    who: &'static Players,
    rebuild: &dyn Fn(Condition) -> Condition,
    valid: &dyn Fn(Condition) -> bool,
) -> Neighbours<Condition> {
    let mut out: Neighbours<Condition> = objects_matching(which, &|o| {
        valid(rebuild(Condition::WasControlledBy(o, who)))
    })
    .into_iter()
    .map(|(name, o)| (name, Condition::WasControlledBy(o, who)))
    .collect();
    out.extend(
        chooser_matching(*who, &|p| {
            valid(rebuild(Condition::WasControlledBy(which, leak(p))))
        })
        .into_iter()
        .map(|(name, p)| (name, Condition::WasControlledBy(which, leak(p)))),
    );
    out
}

pub(super) fn any_was_controlled_by_parts(
    which: Objects,
    who: &Players,
    rebuild: &dyn Fn(Condition) -> Condition,
    valid: &dyn Fn(Condition) -> bool,
) -> Neighbours<Condition> {
    let each = Condition::WasControlledBy(which, leak(*who));
    let mut out: Neighbours<Condition> = chooser_matching(*who, &|p| {
        valid(rebuild(Condition::AnyWasControlledBy(which, leak(p))))
    })
    .into_iter()
    .map(|(name, p)| (name, Condition::AnyWasControlledBy(which, leak(p))))
    .collect();
    if valid(rebuild(each)) {
        out.push(("each of them, not any".to_owned(), each));
    }
    out
}

pub(super) fn object_condition(
    which: Objects,
    wrap: impl Fn(Objects) -> Condition,
    rebuild: &dyn Fn(Condition) -> Condition,
    valid: &dyn Fn(Condition) -> bool,
) -> Neighbours<Condition> {
    objects_matching(which, &|o| valid(rebuild(wrap(o))))
        .into_iter()
        .map(|(name, o)| (name, wrap(o)))
        .collect()
}

pub(super) fn player_condition(
    who: Players,
    wrap: impl Fn(Players) -> Condition,
    rebuild: &dyn Fn(Condition) -> Condition,
    valid: &dyn Fn(Condition) -> bool,
) -> Neighbours<Condition> {
    chooser_matching(who, &|p| valid(rebuild(wrap(p))))
        .into_iter()
        .map(|(name, p)| (name, wrap(p)))
        .collect()
}
