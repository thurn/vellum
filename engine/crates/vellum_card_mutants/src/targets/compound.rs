//! Neighbours of compound filters (`All`, `AnyOf`, `Not`).

use vellum_card::{Filter, Objects, SharedQuality};

use super::super::{Neighbours, leak, leak_slice, node_what, record, what};
use super::{Scope, parts_with};

pub(super) fn compound_parts(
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

#[allow(clippy::too_many_lines, reason = "one arm per filter")]
pub(super) fn not_parts(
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
            record(node, || node_what(part), 1);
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
                | Filter::CameUnderControlThisTurn
                | Filter::PutIntoGraveyardThisCombat
                | Filter::PutIntoGraveyardThisTurn { .. }
                | Filter::DiscardedByYouThisTurn
                | Filter::ExiledWithCardsNamed(_)
                | Filter::GraveArrival(_)
                | Filter::DealtDamageThisTurn
                | Filter::DealtNoncombatDamageThisTurn
                | Filter::WasCast
                | Filter::CastThisTurnByYou
                | Filter::RepresentedByCard
                | Filter::PaidWithManaFrom(_)
                | Filter::SpellCastOrdinalThisTurn(_)
                | Filter::HasDealtDamage
                | Filter::HasDealtCombatDamage
                | Filter::DealtDamageAsSourceThisTurn
                | Filter::LastCardDrawnThisTurn
                | Filter::DealtCombatDamageToYouThisTurn
                | Filter::AttackedYouThisTurn
                | Filter::DealtDamageToYouThisTurn
                | Filter::EnteredSinceYourLastTurnEnded
                | Filter::EnteredUnderYouThisTurn
                | Filter::PutPlusOneCounterOnThisTurn
                | Filter::PutCounterOnThisTurn
                | Filter::AttackedThisCombat
                | Filter::EnlistedThisCombat
                | Filter::TurnedUpThisTurn
                | Filter::Past(_)
                | Filter::ActivatedThisTurn
                | Filter::CouldHaveAttackedThisTurn
                | Filter::BlockedThisTurn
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
                | Filter::HasProtection
                | Filter::HasPartner
                | Filter::HasAwaken
                | Filter::HasMutate
                | Filter::HasCascade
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
                | Filter::BandedWithThis
                | Filter::CrewedOrSaddledThisThisTurn
                | Filter::CrewedThisThisTurn
                | Filter::DealtDamageByThisThisTurn
                | Filter::Greatest(..)
                | Filter::SameNameAsSpellCastThisTurn
                | Filter::GreatestOfController(..)
                | Filter::GreatestAmong(..)
                | Filter::LeastOfController(..)
                | Filter::Least(..)
                | Filter::SharesNameWithAnother(_)
                | Filter::SharesCreatureTypeWith(_)
                | Filter::SharesColorWith(_)
                | Filter::SharesColorWithLibraryTop
                | Filter::SharesMostCommonColor
                | Filter::SharesColorWithLastSpellCast
                | Filter::SharesColorWithActivationMana
                | Filter::SharesLandTypeWith(_)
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

/// The neighbours of `filter`, a [`Filter::SharesOneOf`] of `qualities`: one that asks for each
/// quality alone, and one that asks for none of them.
pub(super) fn shared_parts(
    filter: Filter,
    qualities: &'static [SharedQuality],
    with: &'static Objects,
) -> Neighbours<Filter> {
    (qualities.iter())
        .filter(|_| qualities.len() > 1)
        .map(|one| {
            let alone: &'static [SharedQuality] = std::slice::from_ref(one);
            let only = Filter::SharesOneOf(Box::leak(Box::new(alone)), with);
            (format!("shares {one:?} alone"), only)
        })
        .chain([("shares nothing".to_owned(), Filter::Not(leak(filter)))])
        .collect()
}
