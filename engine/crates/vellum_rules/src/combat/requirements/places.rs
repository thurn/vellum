//! The free places to attack while each is a planeswalker or a player with room for only so many
//! creatures.
//!
//! Implements: none. Counts the requirements of the declaration of attackers (CR 508.1).

use super::must_attack_count;
use super::solitary::may_join;
use crate::bitboard::Bitboard;
use crate::combat::crowded::room_at;
use crate::combat::shared_attack::may_declare;
use crate::combat::unattackable::declared_targets;
use crate::combat::{attack_cost, eligible_attackers};
use crate::continuous::combat_rules::{attack_prices, attacks_for_free};
use crate::fixed::Full;
use crate::layout::{Layout, Queue as _};
use crate::state::{AttackTarget, State};
use crate::table::GameTable;

/// How many more creatures can attack for free, while each place to attack that costs nothing is a
/// planeswalker or a player with room for only so many ([`room_at`]). `None` if another place is free.
#[cold]
#[inline(never)]
pub(super) fn free_places<L: Layout>(s: &State<L>, t: &GameTable) -> Result<Option<usize>, Full> {
    let mut places = 0u64;
    for &opt in declared_targets(s, t)?.as_slice() {
        let place = attack_cost::target_of(s, opt);
        if !attack_prices::is_free(s, t, place)? {
            continue;
        }
        let Some(room) = room_at(s, t, place) else {
            return Ok(None);
        };
        places = places.saturating_add(room);
    }
    Ok(Some(usize::try_from(places).unwrap_or(usize::MAX)))
}

/// Whether `chosen` attacking `target` would take a free place to attack from a creature that obeys
/// more requirements by attacking: there are only so many ([`free_places`]), and as many other
/// creatures obey more. The declaration would obey fewer requirements than it could without paying
/// (see CR 508.1d). Asked only while attacking costs something.
#[cold]
#[inline(never)]
pub(in crate::combat) fn leaves_a_requirement<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    chosen: L::Slot,
    target: AttackTarget<L>,
) -> Result<bool, Full> {
    if !attacks_for_free(s, t, chosen, target)? {
        return Ok(false);
    }
    let Some(places) = free_places(s, t)? else {
        return Ok(false);
    };
    let own = must_attack_count(s, t, chosen)?;
    let mut more = 0;
    let alone = Bitboard::single(chosen);
    for other in eligible_attackers::<L, false>(s, t)
        .filter(|&slot| slot != chosen && may_declare(s, slot) && may_join(s, t, alone, slot))
    {
        more += usize::from(must_attack_count(s, t, other)? > own);
    }
    Ok(more >= places)
}
