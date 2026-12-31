//! The life a spell's targets add to its cost ([`vellum_card::SpellCost::Life`],
//! [`vellum_card::SpellCost::LifePerTarget`]), as "Spells your
//! opponents cast that target this creature cost an additional 3 life to cast." says, beside all
//! the other life casting it takes (see [CR 119.4]): "If a cost or effect allows a player to pay
//! an amount of life greater than 0, the player may do so only if their life total is greater
//! than or equal to the amount of the payment."
//!
//! The life is found as targets are tried, and is kept in the casting once all of them are chosen
//! ([`Casting::target_life`]), since the total cost is then locked in (see CR 601.2f). It is paid
//! after the mana, with the life for Phyrexian symbols ([`super::phyrexian`]). Only a game with a
//! rule that prices a spell by its targets comes here
//! ([`Capability::PricesByTargets`](crate::table::Capability::PricesByTargets)).
//!
//! Implements: none. Adds up life costs that other modules declare the rules of.
//!
//! [CR 119.4]: https://yawgatog.com/resources/magic-rules/#R1194

use crate::card::{Castings, Face};
use crate::game::life;
use crate::ids::Seat;
use crate::profile::Payment;
use crate::layout::{Layout, Number as _};
use crate::state::{Casting, StackEntry, State};
use crate::table::GameTable;

use super::owed;

/// Whether `player` can pay `amount` life in all.
pub(super) fn pays<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, amount: u64) -> bool {
    (i64::try_from(amount).ok())
        .and_then(L::Life::try_from_i64)
        .is_some_and(|amount| life::can_pay_total_to_cast(s, t, player, amount))
}

/// Whether the caster of `entry`, the spell on top of the stack, has the life that the targets of
/// the casting `c` add ([`Casting::target_life`]), `more` life, and all the other life its cost
/// takes. True of a spell whose targets add none.
#[inline]
pub(super) fn covers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
    more: u8,
) -> bool {
    c.target_life == 0 || covers_all(s, t, entry, c, more)
}

#[cold]
#[inline(never)]
fn covers_all<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
    more: u8,
) -> bool {
    let of_a_color = c
        .life_for()
        .map_or(0, |(_, symbols)| 2 * u64::from(symbols));
    let owed = owed::beside(s, t, entry, c) + of_a_color + u64::from(more);
    pays(s, t, c.player, owed + spare(s))
}

/// The life that targets may not take: an agent that plays by itself chooses no targets that
/// only its last life pays for ([`Payment::Greedy`]).
fn spare<L: Layout>(s: &State<L>) -> u64 {
    u64::from(s.profile().payment == Payment::Greedy)
}

/// Whether `player` has the life to cast `face` of the card in `slot`, still where it is cast
/// from, with the options `costs`, where its targets add `life` and symbols of its cost are paid
/// with `paid` life.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn castable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
    life: u8,
    paid: u16,
) -> bool {
    let kept = if life > 0 { spare(s) } else { 0 };
    let owed = owed::beside_cast(s, t, player, slot, face, costs, life) + u64::from(paid) + kept;
    pays(s, t, player, owed)
}
