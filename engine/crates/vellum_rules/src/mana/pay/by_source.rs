//! Which kind of mana each source makes, and which floating mana is spent, for a payment of which what
//! made the mana says which symbols it pays ([`crate::mana::snow`]).
//!
//! Implements: none. The module above pays the costs of CR 605.3 with it.

use vellum_card::mana::SymbolCount;
use vellum_kernel::UnsignedNumber;

use super::super::KINDS;
use super::super::remembered::Paying;
use super::super::snow::{Mana, Needs, relaxed};
use super::super::sources::Sources;
use super::{From, Unit};
use crate::card::{ManaColor, ManaCost};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::state::State;
use crate::table::GameTable;

/// Readies `sources` for a payment of `cost` that asks what made its mana, and returns the cost as the
/// search for plans read it and the payment with how much snow mana it owes.
#[cold]
#[inline(never)]
pub(super) fn begin<L: Layout, N: UnsignedNumber, S: SymbolCount>(
    sources: &Sources<L>,
    cost: ManaCost<N, S>,
    paying: Paying<L>,
) -> (ManaCost<N, S>, Paying<L>) {
    let any_color = paying.snow_any_color();
    sources.need_snow(cost, any_color);
    let owed = if sources.asks_matching() {
        // The plan's snow mana pays more than the {S}: a plan in sequence spends all it can first.
        u64::MAX
    } else {
        cost.snow().into()
    };
    (relaxed(cost, any_color), paying.owing_snow(owed))
}

/// Pushes onto `kinds` the kind of mana that each of `units` is spent as, so that together they pay the
/// symbols of `needs`, and returns how much of each unit is spent as snow mana first: all that a snow
/// source just made, and of floating mana no more than the symbols take, since snow mana that is left
/// may pay a later {S}. Of the kinds a source may make, it makes one that no other mana spent is of
/// where it can, for a spell that counts the colors spent.
#[cold]
#[inline(never)]
pub(super) fn assign<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    needs: &Needs,
    units: &[Unit<L::Slot, L::Mana>],
    paying: &Paying<L>,
    kinds: &mut L::Queue<Option<usize>, 64>,
) -> Result<Vec<u64>, Full> {
    let mut mana: Vec<Mana> = Vec::new();
    // The floating mana of each kind, first the snow mana and then the rest.
    let mut floating = [0u64; KINDS];
    for unit in units.iter().filter(|unit| unit.from == From::Pool) {
        floating[unit.kinds.trailing_zeros() as usize] += unit.n.to_u64();
    }
    for (kind, &n) in floating.iter().enumerate() {
        let snow = paying.snow_held(s, player, ManaColor::ALL[kind]).min(n);
        mana.push(Mana::spent(1 << kind, true, snow));
        mana.push(Mana::spent(1 << kind, false, n - snow));
    }
    let entries = s.player(player).remembered_mana();
    for unit in units {
        let snow = match unit.from {
            // Counted above.
            From::Pool => continue,
            From::Remembered(at) => paying.is_snow(&entries[usize::from(at)]),
            From::Tap(slot)
            | From::Amount(slot, _)
            | From::Consumed(slot)
            | From::Restricted(slot) => paying.makes_snow(s, t, slot),
            From::Hand(_) => false,
        };
        mana.push(Mana::spent(unit.kinds, snow, unit.n.to_u64()));
    }
    debug_assert!(
        needs.paid_by(&mana),
        "a plan the solver accepted pays every symbol"
    );
    for (kind, &n) in floating.iter().enumerate() {
        let at = 2 * kind;
        let split = |mana: &mut Vec<Mana>, snow: u64| {
            mana[at] = Mana::spent(1 << kind, true, snow);
            mana[at + 1] = Mana::spent(1 << kind, false, n - snow);
        };
        // The least snow mana that pays: less never pays where more does not.
        let (mut least, mut enough) = (0, mana[at].most);
        while least < enough {
            let middle = least + (enough - least) / 2;
            split(&mut mana, middle);
            if needs.paid_by(&mana) {
                enough = middle;
            } else {
                least = middle + 1;
            }
        }
        split(&mut mana, enough);
    }
    let mut spent = (floating.iter().enumerate())
        .filter(|&(_, &n)| n > 0)
        .fold(0u8, |spent, (kind, _)| spent | 1 << kind);
    for at in 2 * KINDS..mana.len() {
        let all = mana[at].kinds;
        let unspent = (0..KINDS).filter(|&kind| all & !spent & (1 << kind) != 0);
        let others = (0..KINDS).filter(|&kind| all & spent & (1 << kind) != 0);
        let pays = unspent.chain(others).find(|&kind| {
            mana[at].kinds = 1 << kind;
            needs.paid_by(&mana)
        });
        mana[at].kinds = pays.map_or(all, |kind| 1 << kind);
        spent |= mana[at].kinds;
    }
    let mut taps = 2 * KINDS;
    let mut owed = Vec::with_capacity(units.len());
    for unit in units {
        if unit.from == From::Pool {
            let kind = unit.kinds.trailing_zeros() as usize;
            let snow = &mut mana[2 * kind].most;
            let first = unit.n.to_u64().min(*snow);
            *snow -= first;
            owed.push(first);
            kinds.push(Some(kind))?;
        } else {
            let made = mana[taps];
            taps += 1;
            owed.push(if made.snow { made.most } else { 0 });
            kinds.push(Some(made.kinds.trailing_zeros() as usize))?;
        }
    }
    Ok(owed)
}
