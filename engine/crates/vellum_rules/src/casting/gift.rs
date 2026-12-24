//! Gift's first ability, the promise: the opponent chosen as the spell is cast, whom its
//! effect, or the enters trigger of the permanent it becomes, names "the chosen player".
//!
//! Implements: CR 702.174a, CR 702.174k
//!
//! [CR 702.174a](https://yawgatog.com/resources/magic-rules/#R702174a): "The first ability is
//! always “As an additional cost to cast this spell, you may choose an opponent.” Paying a
//! spell's gift cost follows the rules for paying additional costs in rules 601.2b and
//! 601.2f–h." The choice to pay it is offered with the spell's other optional costs, as kicker
//! is (`legal::ways`), and recorded in its casting options, so its paid kinds include
//! [`CastingKind::Gift`].
//! [CR 702.174k](https://yawgatog.com/resources/magic-rules/#R702174k): "If a spell's
//! controller declares the intention to pay a spell's gift cost, that spell's gift was
//! promised."
//!
//! In a game of two the opponent is the only one, and no question is asked. With more opponents
//! the caster chooses one as they announce the spell, before its modes and targets
//! ([`CastStep::Gift`](crate::state::CastStep::Gift), see CR 601.2b).

use crate::bitboard::Bitboard;
use crate::card::{CastingKind, CastingOption, ChosenKind};
use crate::decision::{Decision, Opt};
use crate::fixed::Full;
use crate::interpret::catalog;
use crate::layout::Layout;
use crate::state::{Casting, StackItem, State};
use crate::table::GameTable;
use vellum_kernel::Seat;
use vellum_kernel::memos::Memo;

/// The spell being cast, on top of the stack, and its caster, if its gift cost is paid. Read only
/// in a game with a card whose casting options act as it is cast or resolves
/// (`Capability::CastResolutionTriggers`).
#[allow(
    clippy::disallowed_methods,
    reason = "the options printed on the face being cast"
)]
fn promising<L: Layout>(s: &State<L>, t: &GameTable) -> Option<(L::Slot, Seat)> {
    let StackItem::Spell {
        object,
        controller,
        card,
        face,
        costs,
        ..
    } = super::steps::top(s).item
    else {
        return None;
    };
    if costs.is_empty()
        || !costs
            .kinds(t.def(card).face(face), t.keyed_grants())
            .contains(CastingKind::Gift)
    {
        return None;
    }
    debug_assert!(
        t.def(card)
            .face(face)
            .casting
            .contains(&CastingOption::Gift)
    );
    Some((object.slot, controller))
}

/// Whether the caster of the spell being cast has a choice of the opponent to promise its gift
/// to: its gift cost is paid, and they have more than one opponent.
#[cold]
#[inline(never)]
pub(super) fn asks<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    promising(s, t).is_some_and(|(_, caster)| s.opponents_of(caster).count() > 1)
}

/// The question of [`CastStep::Gift`](crate::state::CastStep::Gift): which opponent is promised the gift.
#[cold]
#[inline(never)]
pub(super) fn decision<L: Layout>(s: &State<L>, c: &Casting<L>) -> Result<Decision<L>, Full> {
    let spell = super::steps::top(s).object().expect("a spell");
    let about = Bitboard::single(spell.slot);
    let d = catalog::player_decision(s, c.player, ChosenKind::Opponent, about)?;
    Ok(d.expect("more than one opponent to choose among"))
}

/// Remembers the opponent the caster chose for the gift ([`CastStep::Gift`](crate::state::CastStep::Gift)), on the spell
/// ([`Memo::GiftTo`]).
#[cold]
#[inline(never)]
pub(super) fn choose<L: Layout>(s: &mut State<L>, option: Option<Opt<L>>) -> Result<(), Full> {
    let Some(Opt::Player(opponent)) = option else {
        unreachable!("an opponent to promise the gift to");
    };
    let spell = super::steps::top(s).object().expect("a spell");
    s.remember(spell.slot, Memo::GiftTo(opponent))
}

/// Remembers the caster's only opponent as the one promised the gift of the spell just cast, if
/// its gift cost was paid and no opponent was chosen ([`choose`]).
#[cold]
#[inline(never)]
pub(super) fn promise<L: Layout>(s: &mut State<L>, t: &GameTable) -> Result<(), Full> {
    let Some((spell, caster)) = promising(s, t) else {
        return Ok(());
    };
    if s.gift_to(spell).is_some() {
        return Ok(());
    }
    match s.opponents_of(caster).in_seat_order().next() {
        Some(opponent) => s.remember(spell, Memo::GiftTo(opponent)),
        None => Ok(()),
    }
}

/// Has the spell copy in `copy` remember the opponent promised the gift of the spell in
/// `original` (see [CR 707.10]): "A copy of a spell or ability copies both the characteristics
/// of the spell or ability and all decisions made for it, including modes, targets, the value
/// of X, and additional or alternative costs."
///
/// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
#[inline]
pub(crate) fn copy<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    original: L::Slot,
    copy: L::Slot,
) -> Result<(), Full> {
    if !t.can(crate::table::Capability::CastResolutionTriggers) {
        return Ok(());
    }
    match s.gift_to(original) {
        Some(opponent) => s.remember(copy, Memo::GiftTo(opponent)),
        None => Ok(()),
    }
}

/// The opponent promised the gift of the resolving spell in `spell`, read before it moves so
/// the permanent it becomes remembers it too ([`remember`]).
#[inline]
pub(crate) fn promised<L: Layout>(s: &State<L>, t: &GameTable, spell: L::Slot) -> Option<Seat> {
    if t.can(crate::table::Capability::CastResolutionTriggers) {
        s.gift_to(spell)
    } else {
        None
    }
}

/// Has the permanent in `slot`, which a spell whose gift was promised to `opponent` just
/// became, remember it, for its enters trigger's "they" (see CR 702.174b).
#[cold]
#[inline(never)]
pub(crate) fn remember<L: Layout>(
    s: &mut State<L>,
    slot: L::Slot,
    opponent: Seat,
) -> Result<(), Full> {
    match s.permanent_at(slot) {
        Some(permanent) => s.remember(permanent.slot(), Memo::GiftTo(opponent)),
        None => Ok(()),
    }
}
