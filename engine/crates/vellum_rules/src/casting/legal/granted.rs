//! The casts for an alternative cost that a rule change in force gives a spell: free, as
//! Omniscience does, or for a keyword cost, as "Each legendary spell you cast that's one or
//! more colors has web-slinging {G}{W}{U}." and "Artifact cards and red creature cards in your
//! hand have warp {2}{R}." do.
//!
//! Implements: none. The keyword's own rules are `casting::keyed`'s (see CR 702.188a).

use crate::card::{Castings, Face, FaceIx, Governed, GrantedKeyword};
use crate::continuous::rule_change;
use crate::decision::{OPTIONS, Opt, Refusal};
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::state::{RuleKind, State};
use crate::table::{Capability, GameTable};

use super::super::costs::{From, option_sets};
use super::refusal::checked;
use super::ways::free_by_rule;
use super::{Situation, Ways, keep_furthest, refused_on_face};

/// The keyword costs that the rule changes in force give `face` as the card in `slot` is
/// proposed as a spell, by their numbers in the game's [`GameTable::keyed_grants`]. The filter
/// reads the characteristics of the face being cast, in whatever zone the card is. Warp is given
/// to a card in its owner's hand, so the card must have it there too: a card whose other face the
/// filter accepts does not (see CR 712.6a).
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
                && if let Governed::KeyedCost { spells, .. }
                | Governed::GrantWarp { cards: spells, .. } = what
                {
                    rule_change::accepts(spells, face, 0)
                } else {
                    unreachable!("a rule of kind KeyedCost")
                }
        });
        let holds = |condition| crate::interpret::holds_for(s, t, slot, now.player, condition);
        (given
            && grant.condition().is_none_or(holds)
            && (grant.keyword != GrantedKeyword::Warp || s.is_given_warp(t, slot)))
        .then_some(number)
    })
}

/// Shows `visit` each cast of `face` for a keyword cost a rule change gives it, with any of
/// the face's additional costs and the generic mana a permission adds, until it answers
/// `false`. The keyword's cost is an alternative cost, so it is paid with none of the face's own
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
        // A card with warp is cast for it from a hand alone (see CR 702.185a).
        let from_graveyard = !Castings::NONE.with_keyed(number).pays_granted_warp();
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

/// Appends the casts of `face` for a keyword cost that a rule change gives it, in a game with
/// such a rule.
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
    in_own_hand: &dyn Fn() -> bool,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    if t.can(Capability::KeyedCostRule) {
        offer(s, t, now, slot, f, face, ways, in_own_hand, out)?;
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
    in_own_hand: &dyn Fn() -> bool,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    each(
        s,
        t,
        now,
        slot,
        face,
        ways,
        in_own_hand,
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
    Ok(castable)
}
