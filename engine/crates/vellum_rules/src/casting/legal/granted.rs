//! The casts for an alternative cost that a rule change in force gives a spell: free, as
//! Omniscience does, for some mana, as "You may pay {W}{U}{B}{R}{G} rather than pay the mana cost
//! for spells you cast." does, for a keyword cost, as "Each legendary spell you cast that's one
//! or more colors has web-slinging {G}{W}{U}." and "Artifact cards and red creature cards in your
//! hand have warp {2}{R}." do, or for evidence, as "You may collect evidence 10 rather than pay
//! the mana cost for spells you cast." does.
//!
//! Implements: none. The keyword's own rules are `casting::keyed`'s (see CR 702.188a).

use crate::card::{Castings, Face, FaceIx, Governed, GrantedKeyword};
use crate::continuous::rule_change;
use crate::decision::{OPTIONS, Opt, Refusal};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement::event::Sink;
use crate::state::{RuleId, RuleKind, StackItem, State};
use crate::table::{Capability, GameTable};

use super::super::costs::{From, option_sets};
use super::super::steps::top;
use super::refusal::checked;
use super::ways::free_by_rule;
use super::{Situation, Ways, keep_furthest, refused_on_face};
use vellum_card::KeyedGrant;
use vellum_kernel::memos::AbilityKey;

/// The costs of mana, with a keyword or without, that the rule changes in force give `face` as the
/// card in `slot` is proposed as a spell, by their numbers in the game's [`GameTable::keyed_grants`]. The filter
/// reads the characteristics of the face being cast, in whatever zone the card is. Warp is given
/// to a card in its owner's hand, so the card must have it there too: a card whose other face the
/// filter accepts does not (see CR 712.6a). A cost of spells cast from a named zone is for a card
/// there, and one offered once each turn is given while a permanent that says it has not been used
/// this turn.
fn numbers<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face: &Face,
) -> impl Iterator<Item = u8> {
    let in_force = s
        .rules_for(now.player)
        .common(t.rules_of(RuleKind::KeyedCost));
    t.keyed_grants().iter().filter_map(move |(number, grant)| {
        let given = in_force.iter().any(|id| {
            let what = t.rule(id).what;
            what.keyed_grant() == Some(grant)
                && accepts(t, id, face)
                && if let Governed::AlternativeCost {
                    from,
                    once_each_turn,
                    ..
                } = what
                {
                    from.is_none_or(|from| from == s.object(slot).zone())
                        && (!once_each_turn || unused(s, t, now.player, id).is_some())
                } else {
                    true
                }
        });
        let holds = |condition| crate::interpret::holds_for(s, t, slot, now.player, condition);
        (given
            && grant.condition().is_none_or(holds)
            && (grant.keyword != GrantedKeyword::Warp || s.is_given_warp(t, slot)))
        .then_some(number)
    })
}

/// Whether the rule change `id`, of the kind that gives spells a cost of mana, gives it to `face`.
fn accepts(t: &GameTable, id: RuleId, face: &Face) -> bool {
    let (Governed::KeyedCost { spells, .. }
    | Governed::GrantWarp { cards: spells, .. }
    | Governed::AlternativeCost { spells, .. }) = t.rule(id).what
    else {
        unreachable!("a rule of kind KeyedCost")
    };
    rule_change::accepts(spells, face, 0)
}

/// The first permanent of `player` that makes the rule change `id`, one offered once each turn,
/// and has not been used for it this turn.
fn unused<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    id: RuleId,
) -> Option<(L::Slot, AbilityKey)> {
    rule_change::unused_this_turn(s, t, RuleKind::KeyedCost, id, player)
}

/// Uses up the offer that the spell on top of the stack, which `player` has just cast, was cast
/// for, if a permanent gives it once each turn ([`Governed::AlternativeCost`]): the first such
/// permanent whose offer is unused remembers it for the turn, as it would remember using an
/// ability with that limit. No offer is used up where a rule change without the limit gives the
/// spell the same cost.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(in crate::casting) fn use_once_each_turn<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
) -> Result<(), Full> {
    let StackItem::Spell {
        card, face, costs, ..
    } = top(s).item
    else {
        return Ok(());
    };
    let Some(grant) = (costs.granted_keyed()).and_then(|number| t.keyed_grants().get(number))
    else {
        return Ok(());
    };
    let face = t.def(card).face(face);
    let once = |id| {
        matches!(
            t.rule(id).what,
            Governed::AlternativeCost {
                once_each_turn: true,
                ..
            }
        )
    };
    let giving = s.rules_for(player).common(t.rules_of(RuleKind::KeyedCost));
    let gives = |&id: &RuleId| t.rule(id).what.keyed_grant() == Some(grant) && accepts(t, id, face);
    if giving.iter().filter(gives).any(|id| !once(id)) {
        return Ok(());
    }
    let mut offers = giving.iter().filter(gives);
    let Some((permanent, ability)) = offers.find_map(|id| unused(s, t, player, id)) else {
        return Ok(());
    };
    // One of a stack of like tokens is used, and the rest still offer it.
    let permanent = crate::zones::tokens::stack::split_one(s, sink, permanent)?;
    s.mark_ability_used(permanent, ability)
}

/// Shows `visit` each cast of `face` for a cost of mana a rule change gives it, with any of
/// the face's additional costs and the generic mana a permission adds, until it answers
/// `false`. The cost is an alternative cost, so it is paid with none of the face's own
/// and not where the cast is already free or for flashback (see [CR 118.9a]): "Only one
/// alternative cost can be applied to any one spell as it's being cast." A retrace, printed or
/// granted, is an additional cost, so it is paid with this one.
///
/// [CR 118.9a]: https://yawgatog.com/resources/magic-rules/#R1189a
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn each<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face: &Face,
    ways: Ways,
    in_own_hand: &dyn Fn() -> bool,
    visit: &mut dyn FnMut(Castings, u8) -> Result<bool, Full>,
) -> Result<(), Full> {
    for number in numbers(s, t, now, slot, face) {
        let from_graveyard = (t.keyed_grants().get(number)).is_some_and(KeyedGrant::from_graveyard);
        if ways.plain && !ways.alternative {
            for costs in option_sets::<false>(face, true, in_own_hand, |_| false) {
                let costs = costs.with_keyed(number);
                if ways.permitted(s, t, now.player, slot, face, costs)
                    && !visit(costs, ways.increase)?
                {
                    return Ok(());
                }
            }
        }
        if from_graveyard && ways.granted_retrace {
            for costs in option_sets::<false>(face, true, || false, |_| false) {
                if !visit(costs.with_retrace().with_keyed(number), 0)? {
                    return Ok(());
                }
            }
        }
        if from_graveyard && ways.printed_graveyard {
            for costs in option_sets::<true>(face, true, || false, |_| false) {
                if !visit(costs.with_keyed(number), 0)? {
                    return Ok(());
                }
            }
        }
    }
    Ok(())
}

/// Shows `visit` each cast of `face` by collecting evidence rather than paying its mana cost that
/// a rule change in force allows ([`Governed::CollectEvidenceInstead`]), with any of the face's
/// additional costs and the generic mana a permission adds, until it answers `false`. Several
/// rules that allow it give one cast. The filter reads the characteristics of the face being cast.
/// It joins the plain way alone, from wherever that lets the card be cast: it is an alternative
/// cost, so it is not offered where the cast is already free or for another one (see
/// [CR 118.9a]).
///
/// [CR 118.9a]: https://yawgatog.com/resources/magic-rules/#R1189a
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn each_for_evidence<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face: &Face,
    ways: Ways,
    in_own_hand: &dyn Fn() -> bool,
    visit: &mut dyn FnMut(Castings, u8) -> Result<bool, Full>,
) -> Result<(), Full> {
    let in_force = s
        .rules_for(now.player)
        .common(t.rules_of(RuleKind::EvidenceInstead));
    let allowed = in_force.iter().any(|id| {
        let Governed::CollectEvidenceInstead { spells, .. } = t.rule(id).what else {
            unreachable!("a rule of kind EvidenceInstead")
        };
        rule_change::accepts(spells, face, 0)
    });
    if !allowed || !ways.may_be_free() {
        return Ok(());
    }
    for costs in option_sets::<false>(face, true, in_own_hand, |_| false) {
        let costs = costs.with_evidence_instead();
        if ways.permitted(s, t, now.player, slot, face, costs) && !visit(costs, ways.increase)? {
            return Ok(());
        }
    }
    Ok(())
}

/// Appends the casts of `face` for a cost of mana or for evidence that a rule change gives it, in a
/// game with such a rule: at priority, or during the resolution `from` that offers the cast.
#[inline]
#[allow(clippy::too_many_arguments)]
pub(super) fn options<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    f: FaceIx,
    face: &'static Face,
    ways: Ways,
    from: From,
    in_own_hand: &dyn Fn() -> bool,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    if t.can(Capability::KeyedCostRule) {
        offer(s, t, now, slot, f, face, ways, from, in_own_hand, out)?;
    }
    Ok(())
}

/// [`options`], out of line: only a game with such a rule comes here.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn offer<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    f: FaceIx,
    face: &'static Face,
    ways: Ways,
    from: From,
    in_own_hand: &dyn Fn() -> bool,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    // The spell is paid for with this cost, whatever a permission for the card says of its own.
    let from = if from == From::PriorityFree {
        From::Priority
    } else {
        from
    };
    each(
        s,
        t,
        now,
        slot,
        face,
        ways,
        in_own_hand,
        &mut |costs, increase| {
            let refused = refused_on_face(
                s,
                t,
                now,
                slot,
                f,
                face,
                costs,
                from,
                increase,
                false,
                || {},
            );
            if refused.is_none() {
                out.push(Opt::Cast {
                    slot,
                    face: f,
                    costs,
                })?;
            }
            Ok(true)
        },
    )?;
    each_for_evidence(
        s,
        t,
        now,
        slot,
        face,
        ways,
        in_own_hand,
        &mut |costs, increase| {
            let refused = refused_on_face(
                s,
                t,
                now,
                slot,
                f,
                face,
                costs,
                from,
                increase,
                false,
                || {},
            );
            if refused.is_none() {
                out.push(Opt::Cast {
                    slot,
                    face: f,
                    costs,
                })?;
            }
            Ok(true)
        },
    )
}

/// Keeps in `most` the furthest refusal among the free casts of `face` that a rule change
/// allows and those [`options`] would offer, for the card a player clicked; whether one of them
/// may be made.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn castable<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    f: FaceIx,
    face: &'static Face,
    ways: Ways,
    from: From,
    in_own_hand: bool,
    prohibited: &mut bool,
    most: &mut Option<Refusal<L>>,
) -> Result<bool, Full> {
    if ways.may_be_free() && free_by_rule(s, t, now.player, slot, face) {
        for costs in option_sets::<false>(face, true, || in_own_hand, |_| false) {
            let costs = costs.with_free();
            if !ways.permitted(s, t, now.player, slot, face, costs) {
                continue;
            }
            let free = from.without_paying();
            let refused = checked(s, t, now, slot, f, costs, free, ways.increase, || {
                *prohibited = true;
            });
            let Some(r) = refused else {
                return Ok(true);
            };
            keep_furthest(most, r);
        }
    }
    if !t.can(Capability::KeyedCostRule) {
        return Ok(false);
    }
    let mut castable = false;
    each(
        s,
        t,
        now,
        slot,
        face,
        ways,
        &|| in_own_hand,
        &mut |costs, increase| {
            let from = From::Priority;
            let refused = refused_on_face(
                s,
                t,
                now,
                slot,
                f,
                face,
                costs,
                from,
                increase,
                false,
                || {
                    *prohibited = true;
                },
            );
            match refused {
                None => castable = true,
                Some(r) => keep_furthest(most, r),
            }
            Ok(!castable)
        },
    )?;
    if castable {
        return Ok(true);
    }
    each_for_evidence(
        s,
        t,
        now,
        slot,
        face,
        ways,
        &|| in_own_hand,
        &mut |costs, increase| {
            match checked(s, t, now, slot, f, costs, from, increase, || {
                *prohibited = true;
            }) {
                None => castable = true,
                Some(r) => keep_furthest(most, r),
            }
            Ok(!castable)
        },
    )?;
    Ok(castable)
}
