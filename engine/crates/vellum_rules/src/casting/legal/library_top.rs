//! Casts from the top of a library that a rule change lets a player make
//! ([`Governed::CastFromLibraryTop`]), for the card's own costs or for life.
//!
//! Implements: none. Reads the rule changes that permit a cast (see CR 601.3).

use vellum_card::Governed;

use crate::bitboard::Bitboard;
use crate::card::{Face, FaceIx};
use crate::continuous::rule_change;
use crate::decision::{OPTIONS, Opt, Refusal};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::state::{RuleKind, State, Zone};
use crate::table::{Capability, GameTable};

use super::super::costs::{From, option_sets};
use super::refusal::{checked, keep_furthest};
use super::ways::{Ways, free_by_rule};
use super::{Situation, copies, refused};

/// The top card of `player`'s library, if a rule change in force for them lets them cast a
/// face of it from there, as "You may cast creature spells from the top of your library."
/// does (see [CR 601.3]): "A player can begin to cast a spell only if a rule or effect allows
/// that player to cast it". The rule's filter reads the face's own characteristics. Out of
/// line: only a game with such a rule comes here.
///
/// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads each face the card may be cast as"
)]
pub(super) fn source<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
    let Some(top) = s.library_cards_from_top(player).next() else {
        return Bitboard::EMPTY;
    };
    let castable = copies::castable_def(s, t, top, From::Priority).is_some_and(|def| {
        def.face_ixs().map(|f| def.face(f)).any(|face| {
            face.playable()
                && (permits(s, t, player, face, false) || permits(s, t, player, face, true))
        })
    });
    if castable {
        Bitboard::single(top)
    } else {
        Bitboard::EMPTY
    }
}

/// Whether a rule change in force for `player` lets them cast `face` from the top of their
/// library, for life rather than its mana cost if `pay_life`: its filter accepts the spell's
/// own characteristics (see CR 601.3). A face with {X} in its mana cost passes if some X makes
/// the filter accept it ([`library_least_x`]).
#[cold]
#[inline(never)]
pub(super) fn permits<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    face: &Face,
    pay_life: bool,
) -> bool {
    if pay_life {
        // X is 0 when life pays for the spell (see CR 107.3b).
        rules(s, t, player).any(|(spells, life)| life && rule_change::accepts(spells, face, 0))
    } else {
        library_least_x(s, t, player, face).is_some()
    }
}

/// The least X with which a rule change in force for `player` lets them cast `face` from the top
/// of their library for its costs, or none if no X does. X counts in the mana value of the
/// spell (see CR 202.3e), so "cast spells with mana value 4 or greater from the top of your
/// library" asks for a large enough X. A face with no {X} has an X of 0.
#[cold]
#[inline(never)]
pub(in crate::casting) fn library_least_x<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    face: &Face,
) -> Option<u8> {
    rules(s, t, player).next()?;
    let last = if face.cost.x > 0 { u8::MAX } else { 0 };
    (0..=last).find(|&x| {
        rules(s, t, player)
            .any(|(spells, life)| !life && rule_change::accepts(spells, face, x.into()))
    })
}

/// The least X that the permission to cast `face` of the card in `slot` for its costs asks for,
/// if it is in a library ([`library_least_x`]), or 0. No other permission asks for one, so a cast
/// for life or during a resolution (`from`) has none.
#[cold]
#[inline(never)]
pub(super) fn asked_x<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    from: From,
) -> u8 {
    if from == From::Priority && s.object(slot).zone() == Zone::Library {
        library_least_x(s, t, player, face).unwrap_or(0)
    } else {
        0
    }
}

/// The spells each such rule change in force for `player` accepts, and whether it asks for
/// life.
fn rules<'a, L: Layout>(
    s: &State<L>,
    t: &'a GameTable,
    player: Seat,
) -> impl Iterator<Item = (vellum_card::Filter, bool)> + 'a {
    let in_force = rule_change::permissions(s, t, player, RuleKind::CastFromLibraryTop);
    in_force.iter().map(|id| {
        let Governed::CastFromLibraryTop { spells, pay_life } = t.rule(id).what else {
            unreachable!("a rule of kind CastFromLibraryTop");
        };
        (spells, pay_life)
    })
}

/// Whether casting `face` of the card in `slot` with [`crate::card::Castings::FREE`], the
/// alternative cost a rule change gives, costs `player` life equal to its mana value: a rule
/// change lets them cast it from the top of their library for that life, and none lets them
/// cast it from there and also pays for it with nothing, which costs less. So does the
/// permission of a permanent that exiled the card and asks for that life.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(in crate::casting) fn costs_life<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> bool {
    face_costs_life(s, t, player, slot, s.copiable(slot).turned(t, face).face(t))
}

/// [`costs_life`] of a face already read.
pub(in crate::casting) fn face_costs_life<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> bool {
    let zone = s.object(slot).zone();
    zone == Zone::Library && permits(s, t, player, face, true) && !free(s, t, player, slot, face)
        || zone == Zone::Exile && super::super::exiled::asks_life(s, t, player, slot)
}

/// The life `player` would pay to cast the card in `slot` from the top of their library, or from
/// exile as the permanent that exiled it lets them, now rather than its mana cost, whatever its
/// timing: the mana value of `face`, the one cast, where a rule change asks for it. None for any
/// other card. The card in the player's view shows it, for its front, in place of the mana cost.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face that would be cast (see CR 709.3b)"
)]
pub fn life_cost_for_mana<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> Option<u8> {
    let on_top =
        t.can(Capability::LibraryTop) && s.library_cards_from_top(player).next() == Some(slot);
    let exiled = t.can(Capability::CastsExiled) && s.object(slot).zone() == Zone::Exile;
    if !on_top && !exiled {
        return None;
    }
    let face = s.copiable(slot).turned(t, face).face(t);
    (face.playable()
        && !face.types.intersects(vellum_card::Types::LAND)
        && face_costs_life(s, t, player, slot, face))
    .then(|| face.cost.mana_value())
}

/// Whether `player` may cast `face` of the top card of their library in `slot` for nothing: by
/// a permission that asks for no life, and a rule change that gives the free cost.
fn free<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, slot: L::Slot, face: &Face) -> bool {
    t.can(Capability::AlternativeCostRule)
        // X is 0 when the spell is cast for nothing (see CR 107.3b).
        && library_least_x(s, t, player, face) == Some(0)
        && free_by_rule(s, t, player, slot, face)
}

/// Appends the casts of `face`, which [`costs_life`], from the top of the library or from exile
/// for life equal to its mana value rather than its mana cost, with any of the face's additional costs and none of its
/// alternative costs (see CR 118.9a). X is 0 (see CR 107.3b), and a player without the life is
/// offered none (see CR 119.4), which `parts::spell_payable` checks.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(super) fn life_options<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face: FaceIx,
    ways: Ways,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let def_face = s.copiable(slot).turned(t, face).face(t);
    for costs in option_sets::<false>(def_face, true, || false, |_| false) {
        let costs = costs.with_free();
        if refused(
            s,
            t,
            now,
            slot,
            face,
            costs,
            From::PriorityFree,
            ways.increase,
        )
        .is_none()
        {
            out.push(Opt::Cast { slot, face, costs })?;
        }
    }
    Ok(())
}

/// Why none of the casts [`life_options`] lists can be made now: the furthest refusal among
/// them, or none if one can.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(super) fn life_refusal<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L>,
    slot: L::Slot,
    face: FaceIx,
    ways: Ways,
    prohibited: &mut bool,
) -> Option<Refusal<L>> {
    let def_face = s.copiable(slot).turned(t, face).face(t);
    let mut most = Some(Refusal::Timing { by: None });
    for costs in option_sets::<false>(def_face, true, || false, |_| false) {
        let costs = costs.with_free();
        let from = From::PriorityFree;
        let refusal = checked(s, t, now, slot, face, costs, from, ways.increase, || {
            *prohibited = true;
        })?;
        keep_furthest(&mut most, refusal);
    }
    most
}
