//! Whether a player can pay the costs of which what made the mana says which symbols it pays: those with
//! {S}, and those of spells on which mana of snow sources may be spent as though it were mana of any
//! color. Each symbol is matched to one mana by augmenting paths, sharing no code with the solver.
//!
//! Implements: none. Checks the payments of CR 107.4h, which `mana::snow` implements.

use super::check;
use super::payment::{units_without, uses_sequences};
use crate::bitboard::Bitboard;
use crate::card::{AbilityKind, ManaColor, ManaCost, Supertypes};
use crate::ids::Seat;
use crate::invariants::{At, Violation};
use crate::layout::Layout;
use crate::mana::{self, Funds, Paying};
use crate::state::{State, Zone, ZoneKey};
use crate::table::{Capability, GameTable};
use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::mana_memory::marks::ManaMark;

/// One mana the player could spend: the kinds it may be, and whether a snow source makes it.
type Unit = (u8, bool);

/// The mana `player` could spend now, or `None` where this reference can't list it: a game with a
/// source that needs the order of the activations, or with floating mana whose spending is restricted.
fn units<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Option<Vec<Unit>> {
    if uses_sequences(t) || !s.player(player).remembered_mana().is_empty() {
        return None;
    }
    let (snow, others) = (s.battlefield().iter().copied())
        .filter(|&slot| s.controller(slot) == player)
        .partition::<Vec<_>, _>(|&slot| s.supertypes(t, slot).intersects(Supertypes::SNOW));
    let set = |slots: Vec<L::Slot>| {
        (slots.into_iter()).fold(Bitboard::EMPTY, |all, slot| all | Bitboard::single(slot))
    };
    let of_snow = units_without(s, t, player, set(others))?;
    let of_others = units_without(s, t, player, set(snow))?;
    // Both list the floating mana first, by kind.
    let mut all = Vec::new();
    let mut floating = 0;
    for (kind, color) in ManaColor::ALL.into_iter().enumerate() {
        let n = usize::try_from(s.player(player).mana()[color].to_u64()).ok()?;
        let snow = (s.player(player).marked_mana().iter())
            .filter(|m| m.color == color && m.marks & snow_mark(t) != 0)
            .map(|m| usize::from(m.chosen_type))
            .sum::<usize>();
        all.extend((0..n).map(|i| (1 << kind, i < snow)));
        floating += n;
    }
    all.extend(
        of_snow.as_slice()[floating..]
            .iter()
            .map(|&kinds| (kinds, true)),
    );
    all.extend(
        of_others.as_slice()[floating..]
            .iter()
            .map(|&kinds| (kinds, false)),
    );
    Some(all)
}

fn snow_mark(t: &GameTable) -> u8 {
    t.mana_mark(ManaMark::Snow).map_or(0, |mark| 1 << mark)
}

/// Whether `units` pay `cost`, on which mana of snow sources may be spent as mana of any color if
/// `any_color`.
fn pays(units: &[Unit], cost: ManaCost, any_color: bool) -> bool {
    /// The kinds of mana that pay a symbol, and whether only a snow source's does.
    type Symbol = (u8, bool);
    fn augment(
        symbol: usize,
        pays: &dyn Fn(usize, usize) -> bool,
        owner: &mut [Option<usize>],
        seen: &mut [bool],
    ) -> bool {
        for unit in 0..owner.len() {
            if seen[unit] || !pays(symbol, unit) {
                continue;
            }
            seen[unit] = true;
            if owner[unit].is_none_or(|other| augment(other, pays, owner, seen)) {
                owner[unit] = Some(symbol);
                return true;
            }
        }
        false
    }
    const COLORED: u8 = 0b1_1111;
    let mut symbols: Vec<Symbol> = Vec::new();
    for (kind, &n) in cost.symbols.iter().enumerate() {
        symbols.extend((0..n).map(|_| (1 << kind, false)));
    }
    for (pair, n) in cost.hybrid.pairs() {
        symbols.extend((0..n).map(|_| (pair, false)));
    }
    symbols.extend((0..cost.snow()).map(|_| (u8::MAX, true)));
    let pays = |symbol: usize, unit: usize| {
        let ((kinds, only_snow), (makes, snow)) = (symbols[symbol], units[unit]);
        (snow || !only_snow) && (makes & kinds != 0 || (any_color && snow && kinds & COLORED != 0))
    };
    let mut owner = vec![None; units.len()];
    units.len() >= symbols.len() + usize::from(cost.generic)
        && (0..symbols.len())
            .all(|symbol| augment(symbol, &pays, &mut owner, &mut vec![false; units.len()]))
}

/// Whether each activated ability of `player`'s permanents that costs {S} is payable exactly where
/// the mana they could spend pays it, and each spell with {S} in their hand, and each spell they may
/// cast from exile with snow mana as mana of any color.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face a reference cast pays for"
)]
pub(super) fn check_payments<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    funds: &Funds<L>,
) -> Result<(), Violation> {
    if !t.can(Capability::MarksMana) {
        return Ok(());
    }
    let Some(units) = units(s, t, player) else {
        return Ok(());
    };
    for &slot in s
        .battlefield()
        .iter()
        .filter(|&&slot| s.controller(slot) == player)
    {
        for (_, a) in s.abilities(t, slot) {
            let cost = a.cost().mana;
            if a.kind() == AbilityKind::Activated && cost.snow() > 0 {
                let paying = Paying::NOTHING.snowy(t, a);
                check_cost(s, t, player, funds, &units, cost, paying, false)?;
            }
        }
    }
    let exiled = crate::casting::snow_as_any_color_from_exile(s, t, player);
    let hand = s.zone(ZoneKey::Of(player, Zone::Hand));
    for (slots, any_color) in [(hand, false), (exiled, true)] {
        let slots = s.unstacked(slots).fold(Vec::new(), |mut all, slot| {
            all.push(slot);
            all
        });
        for slot in slots {
            let Some(def) = s.card_def(t, slot) else {
                continue;
            };
            for face in def.face_ixs() {
                let cost = def.face(face).cost;
                if (cost.snow() > 0 || any_color) && !cost.has_other_ways() {
                    let paying = Paying::casting(s, t, slot, face)
                        .cast_by(s, t, player)
                        .spending_snow_as_any_color(t, any_color);
                    check_cost(s, t, player, funds, &units, cost, paying, any_color)?;
                }
            }
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn check_cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    funds: &Funds<L>,
    units: &[Unit],
    cost: ManaCost,
    paying: Paying<L>,
    any_color: bool,
) -> Result<(), Violation> {
    // X is announced before payment, as 0 here.
    let cost = ManaCost { x: 0, ..cost };
    let expected = pays(units, cost, any_color);
    let (none, at) = (Bitboard::EMPTY, Some(At::Player(player)));
    check(
        funds.pays_for(s, t, cost, none, paying) == expected,
        "the cached funds disagree with the reference for a cost that asks for snow mana",
        at,
    )?;
    for greedy in [false, true] {
        let sink = &mut crate::replacement::event::Sink::off();
        if let Ok(plans) = mana::plans(s, t, sink, player, cost, none, greedy, paying) {
            check(
                plans.is_empty() != expected,
                "the payment solver disagrees with the reference for a cost that asks for snow mana",
                at,
            )?;
        }
    }
    Ok(())
}
