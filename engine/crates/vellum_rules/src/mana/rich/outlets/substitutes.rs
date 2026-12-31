//! The permanents that pay part of a cost rather than mana, in the search over outlets: those tapped
//! for improvise or waterbending, each for one generic mana, and the creatures tapped for convoke,
//! each for one mana of its colors or one generic mana. One that an outlet has taken pays nothing
//! (see [CR 118.3]): "A player can't pay a cost without having the necessary resources to pay it
//! fully."
//!
//! Implements: none. Counts the permanents that pay in place of mana beside the mana of outlets.
//!
//! [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183

use vellum_card::mana::SymbolCount;
use vellum_kernel::UnsignedNumber;

use super::super::super::remembered::Paying;
use super::super::super::sources::Sources;
use super::several::MOST_PEELED;
use super::{RichSupply, Search, outlets_for, pays_with_outlets};
use crate::bitboard::Bitboard;
use crate::card::ManaCost;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::GameTable;

/// The most creatures that make mana [`pays_with_outlets_and_objects`] tries both as mana sources
/// and as payment in their place, which is `2^BOTH_WAYS` searches, or more with stacks of tokens.
const BOTH_WAYS: usize = 4;

/// The most searches [`pays_with_outlets_and_objects`] makes, however many tokens its stacks of
/// mana makers hold.
const MOST_TRIES: usize = 256;

/// Permanents that may pay part of the cost rather than mana, none of which makes mana in the same
/// payment.
#[derive(Clone, Copy)]
pub(in crate::mana) struct Substitutes<'a, L: Layout> {
    pub(in crate::mana) objects: Bitboard<L::Slot>,
    pub(in crate::mana) pays: Pays<'a, L>,
}

/// What each of [`Substitutes::objects`] pays.
#[derive(Clone, Copy)]
pub(in crate::mana) enum Pays<'a, L: Layout> {
    /// One generic mana, at most this many of them.
    Generic(u8),
    /// One mana of the kinds this gives for it, a bit per [`crate::card::ManaColor`], or one
    /// generic mana.
    Kinds(&'a dyn Fn(&State<L>, L::Slot) -> u8),
}

impl<L: Layout> Substitutes<'_, L> {
    /// What tells `slot` from other permanents that no outlet and no payment tells apart: how many
    /// tokens it holds, and the kinds of mana it pays.
    pub(super) fn sort(&self, s: &State<L>, slot: L::Slot) -> (u64, u8) {
        if !self.objects.contains(slot) {
            return (0, 0);
        }
        let kinds = match self.pays {
            Pays::Generic(_) => 0,
            Pays::Kinds(kinds) => kinds(s, slot),
        };
        (s.multiplicity(slot), kinds)
    }
}

impl<L: Layout> Search<'_, L> {
    /// What mana still has to pay once the permanents not in `used` have paid generic mana, and
    /// `restricted`, the mana that pays only the cost, with what those permanents pay of any other
    /// kind.
    pub(super) fn beside_substitutes(
        &self,
        restricted: &RichSupply,
        used: Bitboard<L::Slot>,
    ) -> (ManaCost<u64, u64>, RichSupply) {
        let Some(Substitutes { objects, pays }) = self.substitutes else {
            return (self.cost, *restricted);
        };
        let available = objects & !used;
        match pays {
            Pays::Generic(most) => {
                let paid = self.s.each_token(available).count().min(u64::from(most));
                (crate::mana::paying_generic(self.cost, paid), *restricted)
            }
            Pays::Kinds(kinds) => {
                let paying = self.s.each_token(available);
                let supply = paying.fold(*restricted, |mut supply, slot, tokens| {
                    let tokens = i64::try_from(tokens).unwrap_or(i64::MAX);
                    supply.add(kinds(self.s, slot), tokens);
                    supply
                });
                (self.cost, supply)
            }
        }
    }
}

/// Whether `player` can pay `cost` for what `paying` is for by activating at least one outlet and
/// tapping any of `objects` rather than paying one mana each, of the kinds `kinds` gives, as
/// convoke does (see CR 702.51a). None of `exclude` pays or is taken. The outlets are activated
/// before any object is tapped to pay (see CR 601.2g), so no object both pays and is taken.
///
/// An object that makes mana is tried both ways, as in [`super::super::objects`], and a stack of
/// such tokens with each number of its tokens tapped, on a copy of the game with them taken off it
/// (see [CR 111.1]: each token is a permanent of its own). Past [`BOTH_WAYS`] of those, the rest
/// are mana sources only, and past [`MOST_TRIES`] searches it gives up, so that the answer may say
/// no to a cost a payment could make, never yes to one it cannot. It says no to a cost that asks
/// for the mana of snow permanents too.
///
/// [CR 111.1]: https://yawgatog.com/resources/magic-rules/#R1111
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(in crate::mana) fn pays_with_outlets_and_objects<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
    objects: Bitboard<L::Slot>,
    kinds: &dyn Fn(&State<L>, L::Slot) -> u8,
) -> Result<bool, Full> {
    if paying.asks_source(&cost) || outlets_for(s, t, player, exclude, paying).is_empty() {
        return Ok(false);
    }
    let sources = Sources::of(s, t, player, exclude, paying)?;
    let mut makers = (sources.classes().iter().map(|c| c.members))
        .chain(sources.extras.iter().map(|e| e.members))
        .fold(Bitboard::EMPTY, |all, members| all | members);
    let mut objects = objects & !exclude;
    let most = cost.total(0).to_u64().min(MOST_PEELED);
    let mut peeled = None;
    // For each maker tried both ways, the permanents that may be tapped, the first ones first.
    let mut groups = Vec::new();
    let slots = (objects & makers).one_per_stack().sorted(|slot| slot);
    for &slot in slots.iter().take(BOTH_WAYS) {
        let mut members = Vec::new();
        let held = s.multiplicity(slot);
        if held > 1 {
            let after = peeled.get_or_insert_with(|| s.clone());
            for _ in 0..(held - 1).min(most) {
                let split = after.split_token_stack(&mut Sink::off(), slot, 1)?;
                objects.insert(split);
                makers.insert(split);
                members.push(split);
            }
        }
        members.push(slot);
        groups.push(members);
    }
    let s = peeled.as_ref().unwrap_or(s);
    let tries = (groups.iter()).fold(1usize, |tries, members| {
        tries.saturating_mul(members.len() + 1)
    });
    for mut chosen in 0..tries.min(MOST_TRIES) {
        let mut tapped = Bitboard::EMPTY;
        for members in &groups {
            let ways = members.len() + 1;
            for &slot in &members[..chosen % ways] {
                tapped.insert(slot);
            }
            chosen /= ways;
        }
        let substitutes = Substitutes {
            objects: (objects & !makers) | tapped,
            pays: Pays::Kinds(kinds),
        };
        let exclude = exclude | tapped;
        if pays_with_outlets(s, t, player, cost, exclude, paying, Some(substitutes))? {
            return Ok(true);
        }
    }
    Ok(false)
}
