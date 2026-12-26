//! Mana abilities activated only as a sorcery, as "{R}, Return this creature to its owner's
//! hand: Add {C}{C}{R}. Activate only as a sorcery." Priority offers one while its player
//! could cast a sorcery, and never while a cost is paid.
//!
//! Implements: none. Offers the activations that `mana::priority` carries out.

use crate::card::{Ability, ObjectAbility};
use crate::casting::sorcery_timing;
use crate::continuous::ability_cost::Begins;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

use super::limits::used_up;
use super::pool::Funds;
use super::price::pays;
use super::priority::mana_price;
use super::raised::kept_from_price;
use super::sources::allowed;

/// Whether `player` can activate now `ability` of the permanent in `slot`, `a`: "Activate only
/// as a sorcery" means they must follow the timing rules for casting a sorcery (see CR 602.5d),
/// and they must be able to pay its mana from what stays once it is returned.
#[cold]
#[inline(never)]
pub(super) fn can_activate<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    (ability, a): (ObjectAbility, &Ability),
    funds: &std::cell::OnceCell<Option<Funds<L>>>,
) -> bool {
    if !sorcery_timing(s, player)
        || !allowed(s, t, slot, a, player, || s.ability_words(t, slot, ability))
        || used_up(s, t, slot, ability, a)
    {
        return false;
    }
    let price = mana_price(s, t, player, slot, ability, a, 0, Begins::Now);
    let exclude = kept_from_price(s, t, player, slot, ability, a);
    (funds.get_or_init(|| Funds::of(s, t, player).ok()).as_ref())
        .is_some_and(|f| pays(s, t, f, player, price, exclude, (slot, ability, a)))
}
