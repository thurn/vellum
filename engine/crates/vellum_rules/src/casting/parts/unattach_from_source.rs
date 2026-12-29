//! Choosing and unattaching an attached permanent from an activated ability's source as a cost
//! ([`CostPart::UnattachFromSource`]): "Unattach an Equipment from Captain America: He deals
//! damage equal to that Equipment's mana value divided as you choose among one, two, or three
//! targets."
//!
//! Implements: none. Chooses and pays a cost part of the rules `casting` declares.
//!
//! The attached permanent is chosen before targets and division ([`CastStep::Reduced`]), because
//! a divided effect may read its mana value to bound the targets and shares (see [CR 601.2d] and
//! see [CR 602.2b]). The ability's stack entry keeps that exact object (`StackItem::Activated`'s
//! `paid` field), and paying the cost verifies it is still attached to the source and matches the
//! filter before unattaching it (see [CR 701.3d]).
//!
//! [CR 601.2d]: https://yawgatog.com/resources/magic-rules/#R6012d
//! [CR 602.2b]: https://yawgatog.com/resources/magic-rules/#R6022b
//! [CR 701.3d]: https://yawgatog.com/resources/magic-rules/#R7013d
//! [`CostPart::UnattachFromSource`]: vellum_card::CostPart::UnattachFromSource

use vellum_card::{Ability, Behavior, DividedTotal, Filter, Prompt, Purpose, SpecIx, Words};
use vellum_kernel::Number as _;

use crate::bitboard::Bitboard;
use crate::decision::{Candidates, Decision, DecisionKind, Opt};
use crate::engine::collapse;
use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{CastStep, Casting, StackEntry, StackItem, State};
use crate::table::GameTable;

use super::super::costs::lock_reduction;
use super::super::divide;
use super::super::own_mana_cost;
use super::super::phyrexian;
use super::super::steps::{settle_optional_payment, top};

/// Whether `entry` is an activated ability whose cost unattaches an attached permanent from its
/// source. One bit test on `Cost::kinds` in a game that has none.
#[inline]
pub(in crate::casting) fn of_entry<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> bool {
    matches!(entry.item, StackItem::Activated { .. })
        && entry
            .ability_in(t)
            .is_some_and(|ability| ability.cost().unattach_from_source().is_some())
}

/// The permanents attached to `source` that match the filter of `ability`'s
/// [`CostPart::UnattachFromSource`] and, where `ability` divides an amount among targets, supply
/// at least one per required target (see CR 601.2d).
#[cold]
#[inline(never)]
pub(in crate::casting) fn candidates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    source: L::Slot,
    ability: &Ability,
    words: Words,
) -> Result<Bitboard<L::Slot>, Full> {
    let Some(filter) = ability.cost().unattach_from_source() else {
        return Ok(Bitboard::EMPTY);
    };
    let mut able = Bitboard::EMPTY;
    for &slot in s.battlefield() {
        if s.object(slot).attached_to() != Some(source)
            || !filter.matches(s, t, slot, player, &words)
        {
            continue;
        }
        if !fits_division(s, t, player, source, ability, slot)? {
            continue;
        }
        able.insert(slot);
    }
    Ok(able)
}

/// Whether choosing `attached` gives every divided target spec on `ability` at least one share
/// per required target (see CR 601.2d).
fn fits_division<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    source: L::Slot,
    ability: &Ability,
    attached: L::Slot,
) -> Result<bool, Full> {
    let Behavior::Data(effect) = ability.body() else {
        return Ok(true);
    };
    let paid = Some(s.object_ref(attached));
    for (index, spec) in ability.targets().iter().enumerate() {
        if spec.minimum == 0 {
            continue;
        }
        let local = SpecIx::new(u8::try_from(index).expect("target spec index fits u8"));
        let Some((_, DividedTotal::Of(amount))) = divide::divided_by(effect, local) else {
            continue;
        };
        let total =
            interpret::amount_for_entry(s, t, source, player, None, *amount, L::Count::ZERO, paid)?;
        if total < u32::from(spec.minimum) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Whether `source` has an attached permanent that can pay `ability`'s
/// [`CostPart::UnattachFromSource`] cost (see CR 118.3 and see CR 601.2d). `true` when the cost
/// has no such part.
#[inline]
pub(in crate::casting) fn payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    source: L::Slot,
    ability: &Ability,
    words: Words,
) -> bool {
    ability.cost().unattach_from_source().is_none()
        || candidates(s, t, player, source, ability, words).is_ok_and(|able| !able.is_empty())
}

/// Asks which attached permanent on the ability's source to unattach.
#[cold]
#[inline(never)]
pub(in crate::casting) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<Decision<L>, Full> {
    let entry = top(s);
    let ability = entry.ability_in(t).expect("an activated ability's entry");
    let source = entry.source().expect("an activated ability's source");
    let able = candidates(s, t, c.player, source.slot, ability, s.entry_words(entry))?;
    Ok(Decision {
        player: c.player,
        decider: c.player,
        kind: DecisionKind::ChooseObject,
        candidates: Candidates::Objects(collapse(s, able)),
        prompt: Prompt::new(Purpose::Choose).most(1),
        about: Bitboard::single(source.slot),
        filter: None,
    })
}

/// Keeps the chosen attached permanent on the activation's stack entry and advances to the next
/// announcement step. Nothing is unattached until the cost is paid.
#[cold]
#[inline(never)]
pub(in crate::casting) fn choose<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    c: &mut Casting<L>,
    option: Option<Opt<L>>,
    object: Option<L::Slot>,
) -> Result<(), Full> {
    let ((Some(Opt::Object(equipment)), _) | (_, Some(equipment))) = (option, object) else {
        unreachable!("an attached permanent to unattach for the cost");
    };
    s.record_paid_object(s.object_ref(equipment));
    let entry = top(s);
    let ability = entry.ability_in(t).expect("an activated ability's entry");
    let mana = own_mana_cost::of(s, t, c.player, entry.source(), ability);
    c.step = if ability.cost().announces_x() || mana.x > 0 {
        CastStep::X
    } else {
        phyrexian::after_x(s, t, entry, c.free())
    };
    lock_reduction(s, t, c)?;
    settle_optional_payment(s, t, c)
}

/// Verifies that the exact permanent chosen at announcement is still attached to the source and
/// matches `filter`, then unattaches it (see CR 701.3d).
#[cold]
#[inline(never)]
pub(super) fn pay<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    filter: &'static Filter,
) -> Result<(), Full> {
    let entry = top(s);
    let source = entry.source().expect("an activated ability's source");
    let equipment = entry
        .paid()
        .expect("the attached permanent chosen at announcement");
    let player = entry.controller();
    let words = s.entry_words(entry);
    let still_attached = s.permanent(source).is_some()
        && s.permanent(equipment).is_some_and(|permanent| {
            let slot = permanent.slot();
            s.object(slot).attached_to() == Some(source.slot)
                && filter.matches(s, t, slot, player, &words)
        });
    assert!(
        still_attached,
        "selected attachment must remain attached to source until cost payment"
    );
    super::source::unattach(s, t, sink, equipment)
}
