//! How many modes a modal spell or ability chooses.
//!
//! Implements: none. Its parent asks for that many (see CR 700.2a).

use vellum_card::{Modal, ModePicks};
use vellum_kernel::UnsignedNumber as _;

use super::{choosing_trigger, definition, every_mode};
use crate::casting::targets::{Itself, paid};
use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::layout::{Layout, Queue as _};
use crate::state::{StackEntry, State};
use crate::table::{Capability, GameTable};

/// The minimum and maximum number of modes `player` chooses for `modal` as it is cast
/// (see CR 601.2b, CR 700.2a): its printed count, as "Choose one or both —" is one
/// to two. A spell cast with its entwine cost chooses every mode without being asked
/// ([`choose_all`]).
///
/// "Choose one. If this spell was kicked, choose any number instead" is one mode, or for the
/// kicked spell from none to all of them ([`Modal::any_if_kicked`]).
///
/// A spree spell chooses one or more ([CR 702.172a]): "Spree means 'Choose one or more modes.
/// As an additional cost to cast this spell, pay the costs associated with those modes.'"
///
/// [CR 702.172a]: https://yawgatog.com/resources/magic-rules/#R702172a
#[cold]
#[inline(never)]
pub(in crate::casting) fn mode_bounds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    modal: &Modal,
    player: crate::ids::Seat,
    itself: Itself<L>,
) -> (u8, u8) {
    if modal.spree {
        return (1, every_mode(modal));
    }
    if modal.choose.x {
        return exactly_x(s, modal, itself);
    }
    if modal.choose.up_to.is_some() && modal.extra.is_none() {
        return (0, most_up_to(s, t, modal));
    }
    let printed = (modal.choose.min, modal.choose.max);
    let Some(extra) = modal.extra else {
        return printed;
    };
    let holds = if let Some(slot) = itself.spell {
        // What the spell being cast pays is on its stack entry, which no ability reads yet.
        if let vellum_card::Condition::Paid(kind) = extra.condition {
            paid::kinds(s, t, itself).contains(kind)
        } else {
            crate::interpret::holds_for(s, t, slot, player, &extra.condition)
        }
    } else {
        // "When you cast this spell, choose one. If it was kicked, choose both instead."
        choosing_trigger(s)
            .is_some_and(|trigger| crate::interpret::holds(s, t, &trigger, &extra.condition))
    };
    if holds {
        // "Choose any number instead": none too (see CR 700.2a).
        let min = if modal.any_number_if_kicked() {
            0
        } else if extra.optional {
            modal.choose.min
        } else {
            extra.max
        };
        (min, extra.max)
    } else {
        printed
    }
}

/// "Choose X": as many modes as the X announced for the spell `itself`, which is on top of the stack
/// while it is cast. Before that no X is announced, and the spell can be cast with X at 0.
#[cold]
#[inline(never)]
fn exactly_x<L: Layout>(s: &State<L>, modal: &Modal, itself: Itself<L>) -> (u8, u8) {
    let entry =
        (s.stack().last()).filter(|entry| entry.spell().map(|spell| spell.slot) == itself.spell);
    let x = entry.map_or(0, |entry| entry.x.to_u8_saturating());
    let x = x.min(ModePicks::most_by_x(modal.modes.len()));
    (x, x)
}

/// Whether the spell of `entry` chooses its modes after its X is announced, because X is how many it
/// chooses ([`vellum_card::ModeCount::exactly_x`]).
#[inline]
pub(in crate::casting) fn chosen_after_x<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> bool {
    t.can(Capability::ModalSpells) && definition(t, entry).is_some_and(|modal| modal.choose.x)
}

/// The X values of `offered` that can be announced for `entry`: for a spell that chooses X modes,
/// those whose modes fit the two bytes that keep them ([`ModePicks::most_by_x`]), and for any other
/// all of them.
#[inline]
pub(in crate::casting) fn x_with_room<L: Layout>(
    t: &GameTable,
    entry: &StackEntry<L>,
    offered: L::Queue<Opt<L>, OPTIONS>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    if !chosen_after_x(t, entry) {
        return Ok(offered);
    }
    let modes = definition(t, entry).map_or(1, |modal| modal.modes.len());
    let most = u64::from(ModePicks::most_by_x(modes));
    let mut kept = L::Queue::default();
    for &option in offered.iter() {
        if matches!(option, Opt::Number(x) if x.to_u64() <= most) {
            kept.push(option)?;
        }
    }
    Ok(kept)
}

/// The most modes the spell or triggered ability on top of the stack may choose where it says
/// "choose up to" a number or an amount ([`vellum_card::ModeCount::up_to`]): the amount, read of the ability as its
/// modes are chosen, and never more than it has modes, since none is chosen twice (see
/// CR 700.2d).
#[cold]
#[inline(never)]
fn most_up_to<L: Layout>(s: &State<L>, t: &GameTable, modal: &Modal) -> u8 {
    if let Some(number) = modal.choose.up_to_number() {
        return number;
    }
    let (Some(&amount), Some(trigger)) = (modal.choose.up_to, choosing_trigger(s)) else {
        return modal.choose.max;
    };
    let most = crate::interpret::amount_of_trigger(s, t, &trigger, amount);
    // An amount too large to read is more than the ability has modes.
    most.map_or(modal.choose.max, |most| {
        u8::try_from(most).map_or(modal.choose.max, |most| most.min(modal.choose.max))
    })
}
