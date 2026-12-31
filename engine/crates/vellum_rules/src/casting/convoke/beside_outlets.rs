//! Convoke beside a mana ability whose cost takes objects its controller chooses
//! ([`super::super::outlets`]), such as "Sacrifice a creature: Add {B}{B}", in one payment.
//!
//! The player activates mana abilities and then pays, tapping creatures for convoke as they do
//! (see CR 601.2g and see CR 601.2h). So a creature that such an ability sacrifices pays nothing
//! for convoke. The questions come in the other order here, as they do for improvise: first which
//! creatures convoke, then which objects the mana abilities take. A creature that has convoked the
//! spell is therefore kept from every mana ability activated for the rest ([`convokers`]), and each
//! creature is offered only if others can pay for all that is left.
//!
//! Implements: none. The module above declares the rules of convoke.

use super::{ForObjects, kinds, make_payment, objects};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::mana::{self, Funds};
use crate::state::{Casting, LinkKind, Memo, ObjectRef, StackEntry, State};
use crate::table::{Capability, GameTable};
use crate::zones::tokens::stack::split_one;
use vellum_kernel::layout::PaymentCost;
use vellum_kernel::memos::Link;

use super::super::costs::spent_by_entry;
use super::super::mana_payment::PermanentCost;
use super::super::outlets;
use super::super::steps::top;

/// What else the cost of a spell with convoke takes, which a mana ability must leave.
#[derive(Clone, Copy)]
pub(in crate::casting) struct Rest<'a, L: Layout> {
    /// What no mana ability may take or tap.
    pub(in crate::casting) held: Bitboard<L::Slot>,
    /// The spell's parts that take objects a mana ability could take instead.
    pub(in crate::casting) other: Option<&'a PermanentCost<L>>,
}

impl<L: Layout> Rest<'_, L> {
    /// Nothing, or what the caller checks once the mana is found payable.
    pub(in crate::casting) const NOTHING: Self = Rest {
        held: Bitboard::EMPTY,
        other: None,
    };

    pub(in crate::casting) fn holding(held: Bitboard<L::Slot>) -> Self {
        Rest { held, other: None }
    }
}

/// Whether the cards of the game let one payment both convoke and activate such a mana ability.
#[inline]
pub(in crate::casting) fn possible(t: &GameTable) -> bool {
    t.can(Capability::ManaOutlet) && t.can(Capability::PaysWithObjects)
}

/// The creatures tapped so far to convoke `spell`, which is being cast.
#[cold]
#[inline(never)]
pub(in crate::casting) fn convokers<L: Layout>(
    s: &State<L>,
    spell: ObjectRef<L>,
) -> Bitboard<L::Slot> {
    s.linked(LinkKind::Convoked, spell)
}

/// Has the creature in `slot` remember that it convoked `spell`, in a game that asks.
#[inline]
pub(super) fn remember<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
    spell: ObjectRef<L>,
) -> Result<(), Full> {
    if (t.can(Capability::ReadsConvokers) || possible(t)) && s.permanent_at(slot).is_some() {
        s.remember(slot, Memo::Convoked(Link::to(spell)))?;
    }
    Ok(())
}

/// Ends what [`remember`] had the creatures remember once the mana of `entry` is paid, in a game
/// where only its payment asks.
#[inline]
pub(in crate::casting) fn paid<L: Layout>(s: &mut State<L>, t: &GameTable) {
    if possible(t)
        && !t.can(Capability::ReadsConvokers)
        && let Some(spell) = top(s).spell()
    {
        s.forget_convoked(spell);
    }
}

/// Whether `player` can pay `cost` as [`super::convoke_pays`] says, activating such a mana ability
/// first, with everything in `rest` payable after it.
#[allow(clippy::too_many_arguments)]
#[inline]
pub(super) fn pays<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    funds: &Funds<L>,
    player: Seat,
    index: u8,
    cost: ForObjects<L>,
    paying: mana::Paying<L>,
    kept: Bitboard<L::Slot>,
    rest: Rest<'_, L>,
) -> Result<bool, Full> {
    if index != super::CONVOKE_PART || !outlets::offered(s, t, player) {
        return Ok(false);
    }
    pays_after_one(s, t, funds, player, cost, paying, kept, rest)
}

#[allow(clippy::too_many_arguments)]
#[cold]
#[inline(never)]
fn pays_after_one<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    funds: &Funds<L>,
    player: Seat,
    cost: ForObjects<L>,
    paying: mana::Paying<L>,
    kept: Bitboard<L::Slot>,
    rest: Rest<'_, L>,
) -> Result<bool, Full> {
    let exclude = kept | rest.held;
    // A creature held for another part of the cost still convokes, unless that part taps it.
    let able = objects(s, player, super::CONVOKE_PART) & !kept;
    let kinds = |s: &State<L>, slot| kinds(s, super::CONVOKE_PART, slot);
    if !cost.pays_with_outlets(s, t, funds, exclude, paying, able & !rest.held, &kinds)? {
        return Ok(false);
    }
    let Some(other) = rest.other else {
        return Ok(true);
    };
    // The search above takes any creature. One that must be left for the spell's other parts is
    // found by trying each activation in turn, as `PermanentCost::payable` does for mana alone.
    let left = outlets::most_activations::<L>(cost.cost);
    let now = Trying {
        t,
        player,
        cost,
        paying,
        exclude,
        able,
        other,
    };
    now.pays_after(s, left)
}

/// The fixed inputs of a search for the activations that leave every part of a cost payable.
struct Trying<'a, L: Layout> {
    t: &'a GameTable,
    player: Seat,
    cost: ForObjects<L>,
    paying: mana::Paying<L>,
    exclude: Bitboard<L::Slot>,
    able: Bitboard<L::Slot>,
    other: &'a PermanentCost<L>,
}

impl<L: Layout> Trying<'_, L> {
    /// Whether at most `left` activations from `s` pay the cost with convoke, one at least.
    fn pays_after(&self, s: &State<L>, left: u64) -> Result<bool, Full> {
        if left == 0 {
            return Ok(false);
        }
        let keeps = |after: &State<L>, _: PaymentCost<L>| {
            // No activation gives back what an earlier one took.
            if !self.other.rest_is_payable(after, self.t)? {
                return Ok(false);
            }
            let funds = Funds::of(after, self.t, self.player)?;
            let able = objects(after, self.player, super::CONVOKE_PART) & self.able;
            let of = |s: &State<L>, slot| kinds(s, super::CONVOKE_PART, slot);
            let (cost, paying) = (self.cost, self.paying);
            let pays = |s: &State<L>, funds: &Funds<L>, spared| {
                let exclude = self.exclude | spared;
                cost.pays_with_objects(s, self.t, funds, exclude, paying, able, &|slot| of(s, slot))
            };
            let (t, exclude) = (self.t, self.exclude);
            if (self.other).leaves_rest(after, t, &funds, exclude, paying, cost, &pays)? {
                return Ok(true);
            }
            let able = able & !self.exclude;
            Ok(
                cost.pays_with_outlets(after, self.t, &funds, self.exclude, paying, able, &of)?
                    && self.pays_after(after, left - 1)?,
            )
        };
        let (cost, exclude, paying) = (self.cost.cost, self.exclude, self.paying);
        outlets::payable_through(s, self.t, self.player, cost, exclude, paying, &keeps)
    }
}

/// Whether the caster of the spell on top of the stack can pay `cost`, what is left of it once the
/// creature in `slot` convokes it, with other creatures, mana and such mana abilities.
#[cold]
#[inline(never)]
pub(super) fn pays_after_tapping<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    slot: L::Slot,
    cost: ForObjects<L>,
    paying: mana::Paying<L>,
    kept: Bitboard<L::Slot>,
) -> Result<bool, Full> {
    let after = outlets::simulate(s, t, |after, sink| {
        let one = split_one(after, sink, slot)?;
        let spell = top(after).spell();
        make_payment(after, t, sink, one, spell)
    })?;
    let entry = top(&after);
    let funds = Funds::of(&after, t, c.player)?;
    let other = other_parts(&after, t, c, entry);
    let rest = Rest {
        held: spent_by_entry(&after, t, entry),
        other: other.as_ref(),
    };
    pays_after_one(&after, t, &funds, c.player, cost, paying, kept, rest)
}

/// The parts of the spell `entry` that `c` casts which take objects a mana ability could take.
pub(super) fn other_parts<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
) -> Option<PermanentCost<L>> {
    use vellum_kernel::UnsignedNumber as _;
    PermanentCost::of_entry(s, t, entry, c.cost_choice())
        .map(|other| other.with_squad(c.replicates.to_u64()))
}
