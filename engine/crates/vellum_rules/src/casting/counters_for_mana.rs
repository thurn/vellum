//! Paying a player's counters rather than a spell's mana cost: as many as its mana value, as an
//! effect that offers the cast while it resolves says (`vellum_card`'s
//! [`CastTerms::counters_for_mana_value`]).
//!
//! Implements: none. Pays an alternative cost that an effect names (see CR 118.9).
//!
//! The spell keeps [`CostChange::PaysCounters`] while it is on the stack. The rest of its cost,
//! additional costs and cost increases, is paid as any spell's is (see CR 118.9d): "If an
//! alternative cost is being paid to cast a spell, any additional costs, cost increases, and cost
//! reductions that affect that spell are applied to that alternative cost." The counters are paid as
//! the first of the parts that are not mana, as the life of [`super::life_for_mana`] is.

use crate::card::{CastTerms, Castings, CostPart, Face, FaceIx};
use crate::decision::Opt;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{Continuous, CostChange, CounterKind, Duration, State};
use crate::table::{Capability, GameTable};
use vellum_kernel::reference::Spell;

use super::parts::{counter_payment_fits, pay_player_counters};
use super::steps::top;

/// The counters that casting `face` of the card in `slot`, which is still where it is cast from,
/// takes rather than its mana cost, as the `terms` of a resolving effect's offer say. With X as 0,
/// the mana value is that of the mana cost printed on the face cast (see CR 107.3b).
#[inline]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the mana cost of the face being cast (see CR 709.3b)"
)]
pub(super) fn chosen<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
    terms: Option<CastTerms>,
) -> Option<(CounterKind, u8)> {
    if !t.can(Capability::PlayerCounters) {
        return None;
    }
    let kind = terms?.counters_for_mana_value?;
    let face = s.copiable(slot).turned(t, face).face(t);
    Some((kind, mana_value(s, t, player, slot, face)))
}

/// The mana value of the spell of `face`, with X as 0 unless its text says what X is.
fn mana_value<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> u8 {
    super::costs::defined_x::settled(s, t, player, slot, face)
        .map_or(face.cost.mana_value(), |face| face.cost.mana_value())
}

/// Notes on `spell`, just put on the stack, the counters it is cast for.
#[cold]
#[inline(never)]
pub(super) fn begin<L: Layout>(
    s: &mut State<L>,
    spell: Spell<L>,
    (kind, count): (CounterKind, u8),
) -> Result<(), Full> {
    let card = top(s).card();
    let cost = Continuous::Cost(spell, CostChange::PaysCounters { kind, count });
    s.start_effect(card, cost, Duration::Indefinite)
}

/// Whether `player` has `count` counters of `kind` and those of the same kind that the parts of the
/// cost of `face` with `costs` take ([CR 118.3]): "A player can't pay a cost without having the
/// necessary resources to pay it fully."
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
fn fits<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    face: &Face,
    costs: Castings,
    (kind, count): (CounterKind, u8),
) -> bool {
    let others: u32 = face
        .cost_parts(costs, t.keyed_grants())
        .map(|part| {
            if let CostPart::PayCounters(other, n) = *part
                && other == kind
            {
                u32::from(n)
            } else {
                0
            }
        })
        .sum();
    counter_payment_fits(s, t, player, kind, others + u32::from(count))
}

/// Whether `player` can pay the counters of `kind` that `option`, a cast a resolving effect offers
/// for as many as the spell's mana value, takes. True of an option that casts nothing.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the mana cost of the face being cast (see CR 709.3b)"
)]
pub(super) fn affordable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    option: Opt<L>,
    kind: CounterKind,
) -> bool {
    let Opt::Cast { slot, how } = option else {
        return true;
    };
    let (face, costs) = how.parts();
    let face = s.copiable(slot).turned(t, face).face(t);
    let count = mana_value(s, t, player, slot, face);
    fits(s, t, player, face, costs, (kind, count))
}

/// Pays the counters of the spell being cast, if it is cast for some.
#[cold]
#[inline(never)]
pub(super) fn pay<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    let entry = top(s);
    let player = entry.controller();
    if let Some(spell) = entry.spell()
        && let Some((kind, count)) = s.counters_for_cost(spell)
    {
        pay_player_counters(s, t, sink, player, kind, count)?;
    }
    Ok(())
}
