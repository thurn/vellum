//! The rollout policy's answer at priority when special actions and costs are offered.

use super::{
    Candidate, Candidates, Capability, Choice, Decision, DecisionKind, Layout, Opt, Pick, Policy,
    Queue,
};
use crate::bounded::Quantity as _;

/// Specialized scoring is reached only in games whose cards need it. The common
/// scoring loop has no ability-use test in its priority or target candidate scores.
#[cold]
#[inline(never)]
pub(in crate::rollout) fn special_choice<L: Layout>(
    policy: &Policy<'_, L>,
    d: &Decision<L>,
    pick: &mut Pick<'_, '_>,
) -> Option<Choice> {
    let restricts = policy.t.can(Capability::AbilityUsedThisTurn);
    match d.kind {
        DecisionKind::Priority | DecisionKind::CastOffer if restricts => {
            Some(pick.choose(d, |c| priority_with_special_costs::<L, true>(policy, d, c)))
        }
        DecisionKind::Priority | DecisionKind::CastOffer => {
            Some(pick.choose(d, |c| priority_with_special_costs::<L, false>(policy, d, c)))
        }
        DecisionKind::Target if restricts => {
            let scores = policy.untap_target_scores()?;
            Some(pick.choose(d, scores))
        }
        _ => None,
    }
}

#[allow(
    clippy::disallowed_methods,
    reason = "reads the mana value of the face being cast (see CR 709.3b)"
)]
fn offered_life_cost<L: Layout>(p: &Policy<'_, L>, d: &Decision<L>, o: Opt<L>) -> Option<u8> {
    if d.kind != DecisionKind::CastOffer {
        return None;
    }
    let Opt::Cast { slot, how } = o else {
        return None;
    };
    let face = how.face();
    let resolving = p.obs.shown().stack().last()?.ability_in(p.t)?;
    let asks_life = matches!(
        resolving.body(),
        vellum_engine::card::Behavior::Data(effect)
            if effect.any(&|e| matches!(
                e,
                vellum_engine::card::Effect::MayCast { terms, .. } if terms.pay_life_mana_value
            ))
    );
    asks_life
        .then(|| p.obs.card(slot))
        .flatten()
        .map(|card| p.t.def(card).face(face).cost.mana_value())
}

#[allow(
    clippy::disallowed_methods,
    reason = "reads the mana value of the face being cast (see CR 709.3b)"
)]
fn granted_life_cost<L: Layout>(p: &Policy<'_, L>, o: Opt<L>) -> Option<u8> {
    let Opt::Cast { slot, how } = o else {
        return None;
    };
    let (face, costs) = how.parts();
    costs
        .granted_keyed()
        .and_then(|number| p.t.keyed_grants().get(number))
        .is_some_and(vellum_engine::card::KeyedGrant::pays_life_for_mana_value)
        .then(|| p.obs.card(slot))
        .flatten()
        .map(|card| p.t.def(card).face(face).cost.mana_value())
}

/// Scores a priority or cast-offer candidate in a game with an alternative-cost rule or
/// Phyrexian mana: skips paid casts offered free, and skips priority casts or activations
/// whose least Phyrexian life payment leaves life at five or less. Out of line.
#[cold]
#[inline(never)]
fn priority_with_special_costs<L: Layout, const RESTRICTED: bool>(
    p: &Policy<'_, L>,
    d: &Decision<L>,
    c: Candidate<L>,
) -> Option<i32> {
    let o = c.option()?;
    if p.t.can(Capability::AlternativeCostRule)
        && let Opt::Cast { slot, how } = o
        && !how.costs().is_free()
        // No cast is both free and for what a permission asks beside the other costs.
        && how.costs().added_way().is_none()
        && let Candidates::Options(options) = &d.candidates
    {
        let (face, costs) = how.parts();
        let free = Opt::cast(slot, face, costs.with_free());
        if options.iter().any(|&other| other == free) {
            return None;
        }
    }
    if d.kind == DecisionKind::Priority
        && let Opt::Cast { slot, how } = o
        && how.costs().is_free()
        && p.t.can(Capability::Dungeons)
        && p.t.can(Capability::AlternativeCostRule)
        && super::super::dungeon::repeated_venture(p, slot)
    {
        return None;
    }
    // A cast for life from a once-per-turn rule (Access Maze, Demon of Fate's Design), a
    // next-spell life cost (Marshland Bloodcaster), or an immediate offer (Bismuth Mindrender)
    // is held back when it would leave the player at five life or less (including lethal payments).
    if p.t.can(Capability::LifeForManaValue)
        && let Some(life) = granted_life_cost(p, o).or_else(|| offered_life_cost(p, d, o))
        && p.obs.player(p.me).life().quantity_i64() - i64::from(life) <= 5
    {
        return None;
    }
    // A cast for life from the top of a library, or of a card a permanent exiled, is held back
    // as a costly Phyrexian payment is.
    if p.t
        .can_either(Capability::LibraryTop, Capability::CastsExiled)
        && let Opt::Cast { slot, how } = o
        && how.costs().is_free()
        && let Some(life) =
            vellum_engine::life_cost_for_mana(p.obs.shown(), p.t, p.me, slot, how.face())
        && p.obs.player(p.me).life().quantity_i64() - i64::from(life) <= 5
    {
        return None;
    }
    // So is a commander whose tax is paid with life.
    if p.t.can(Capability::CommanderTaxInLife)
        && let Opt::Cast { slot, .. } = o
        && let Some(life) = vellum_engine::commander_life_cost(p.obs.shown(), p.t, p.me, slot)
        && p.obs.player(p.me).life().quantity_i64() - i64::from(life) <= 5
    {
        return None;
    }
    // So is one from a graveyard for life beside its other costs.
    if p.t.can(Capability::CastsFromGraveyard)
        && let Opt::Cast { slot, .. } = o
        && let Some(life) = vellum_engine::graveyard_life_cost(p.obs.shown(), p.t, p.me, slot)
        && p.obs.player(p.me).life().quantity_i64() - i64::from(life) <= 5
    {
        return None;
    }
    if p.t.can(Capability::Phyrexian)
        && d.kind == DecisionKind::Priority
        && p.phyrexian_too_costly(o)
    {
        return None;
    }
    match (d.kind, o) {
        (DecisionKind::CastOffer, Opt::Cast { slot, how }) => {
            let (face, costs) = how.parts();
            Some(p.cast(slot, face, costs))
        }
        (DecisionKind::CastOffer, Opt::Pass) => Some(0),
        (DecisionKind::CastOffer, Opt::PlayLand(_) | Opt::PlayLandFace { .. }) => {
            Some(p.action_with::<RESTRICTED>(o))
        }
        (DecisionKind::CastOffer, _) => None,
        _ => Some(p.action_with::<RESTRICTED>(o)),
    }
}
