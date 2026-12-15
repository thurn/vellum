//! Targets whose choice would raise what the spell being cast costs past what its caster can
//! pay, as "Spells your opponents cast that target this creature cost {2} more to cast" does
//! ([`vellum_card::Filter::Targets`] in a rule that changes spell costs). The total cost is
//! determined after the targets are announced (see [CR 601.2f]), and the caster must pay it
//! (see [CR 601.2h]): "The player pays the total cost." An announcement that leaves it
//! unpayable would be an illegal action (see CR 601.2), so such a target is not offered, and
//! a spell with no target that leaves it payable is not offered at all.
//!
//! Implements: none. Offers only the targets whose cost the caster can pay.
//!
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
//! [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h

use crate::bitboard::Bitboard;
use crate::card::{Ability, Face, SpecIx, TargetSpec};
use crate::continuous::spell_cost::{priced_by_targets, target_raise};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::state::{Casting, StackEntry, StackItem, State, Target};
use crate::table::{Capability, GameTable};

use super::{Itself, TargetSet, candidates_through, printed_on};

/// Whether the game has a rule that changes a spell's cost by what the spell targets, so a
/// target choice is checked against what the caster can pay.
#[inline]
pub(in crate::casting) fn priced(t: &GameTable) -> bool {
    t.can(Capability::ManaValueAmount) && priced_by_targets(t)
}

/// Removes from `set` the targets the spell on top of the stack, being cast, could not pay
/// for were it to choose them for its `spec`th target, after the targets it has chosen.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the cost of the face the spell is cast with"
)]
pub(super) fn affordable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    set: &mut TargetSet<L>,
) -> Result<(), Full> {
    let StackItem::Spell { .. } = entry.item else {
        return Ok(());
    };
    let face = t.def(entry.card()).face(entry.face());
    let x = vellum_kernel::UnsignedNumber::to_u64(entry.x);
    let chosen = Queue::as_slice(&entry.targets);
    let now = target_raise(s, t, c.player, face, x, chosen)?;
    let cost = super::super::costs::total_cost(s, t, entry, c)?;
    let payability = super::super::costs::Payability::of(s, t, entry);
    let pays = |target: Target<L>| -> Result<bool, Full> {
        let mut with: L::Queue<Target<L>, { crate::state::TARGETS }> = entry.targets.clone();
        with.push(target)?;
        let raise = target_raise(s, t, c.player, face, x, Queue::as_slice(&with))? - now;
        if raise <= 0 {
            return Ok(true);
        }
        let mut raised = cost;
        raised.generic = add(raised.generic, raise);
        payability.covers(s, t, c, entry, raised)
    };
    let mut objects = Bitboard::EMPTY;
    for slot in set.objects.sorted(|slot| slot) {
        if pays(Target::object(c.spec, s.object_ref(slot)))? {
            objects.insert(slot);
        }
    }
    set.objects = objects;
    for player in set.players.in_seat_order() {
        if !pays(Target::player(c.spec, player))? {
            set.players.remove(player);
        }
    }
    Ok(())
}

/// Whether a spell not yet cast, with `ability`, has a target for its first required target
/// spec that leaves the cost `payable` says it can pay with the raise that target brings.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(in crate::casting) fn some_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    ability: Option<&Ability>,
    face: &Face,
    you: Seat,
    itself: Itself<L>,
    x: u64,
    mut payable: impl FnMut(i64) -> Result<bool, Full>,
) -> Result<bool, Full> {
    let Some((n, spec)) = ability.and_then(|a| first_required(a.targets())) else {
        return Ok(true);
    };
    let spec_ix = SpecIx::new(n);
    let words = printed_on(s, itself, None);
    let set = candidates_through(s, t, spec, you, itself, x, None, words);
    for slot in set.objects.sorted(|slot| slot) {
        let target = Target::object(spec_ix, s.object_ref(slot));
        if payable(target_raise(s, t, you, face, x, &[target])?)? {
            return Ok(true);
        }
    }
    for player in set.players.in_seat_order() {
        if payable(target_raise(
            s,
            t,
            you,
            face,
            x,
            &[Target::player(spec_ix, player)],
        )?)? {
            return Ok(true);
        }
    }
    Ok(set.abilities != 0 && payable(0)?)
}

/// The first target spec a spell must choose a target for, and its index.
fn first_required(specs: &[TargetSpec]) -> Option<(u8, &TargetSpec)> {
    specs
        .iter()
        .zip(0u8..)
        .find(|(spec, _)| !(spec.optional && spec.minimum == 0))
        .map(|(spec, n)| (n, spec))
}

/// `generic` changed by `raise`, at least zero.
pub(in crate::casting) fn add<N: vellum_kernel::layout::UnsignedNumber>(
    generic: N,
    raise: i64,
) -> N {
    let total = i64::try_from(generic.to_u64())
        .unwrap_or(i64::MAX)
        .saturating_add(raise);
    N::saturating_from_i64(total.max(0))
}
