//! Whether an activation can be paid for once life pays for some of the symbols of its cost.
//!
//! Implements: none. Checks payments that `casting::phyrexian` and `casting::color_for_life` make.

use crate::card::{Ability, ObjectAbility};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::mana;
use crate::state::State;
use crate::table::GameTable;

use super::super::super::costs::activation_mana_at;
use super::super::super::timing::activated;
use super::super::super::{color_for_life, cost_choice, owed, own_mana_cost};
use super::super::{Situation, spare_moved, spent_by_cost};
use super::{activation_mana_payable, activation_pays};

/// The least number of symbols (at least 1) that the player must pay with 2 life each to pay the
/// mana cost of `a` on `slot`, or `None` if no such payment makes it payable: the Phyrexian ones
/// (see CR 107.4f), and those of a color that a rule lets them pay with life. `x` is its X.
#[cold]
#[inline(never)]
pub(super) fn least_symbols<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
    x: u64,
) -> Option<u8> {
    let player = now.player;
    // The symbols of a cost that only mana of a chosen color pays stand for generic mana, so no life
    // pays for them ([`Ability::spends_only_mana_of_chosen_color`]).
    let color = color_for_life::color_to_cast(s, t, player)
        .filter(|_| !a.spends_only_mana_of_chosen_color());
    let Some(color) = color else {
        return plain_symbols(s, t, player, slot, a, x);
    };
    let at = |phyrexian| activation_mana_at(s, t, player, slot, a, x, phyrexian).ok();
    let cost = at(0)?;
    let choice = cost_choice::life_of_least(s, t, player, slot, None, a.cost().parts(), 0);
    let beside = u64::from(owed::life_of(a.cost(), x)) + u64::from(choice);
    let others = if cost.phyrexian_color() == Some(color.index()) {
        0
    } else {
        mana::life_symbols(s, t, player, cost.phyrexian())
    };
    (0..=others)
        .filter_map(|phyrexian| {
            let left = at(phyrexian)?;
            let beside = beside + 2 * u64::from(phyrexian);
            let most = color_for_life::most(s, t, player, left.symbols_of(color), beside);
            let n = (0..=most).find(|&n| {
                let life = 2 * (u16::from(n) + u16::from(phyrexian));
                let left = left.paying_life_of(color, n);
                n + phyrexian > 0
                    && activation_pays(s, t, now, slot, ability, a, left, x, life, None)
            })?;
            Some(n.saturating_add(phyrexian))
        })
        .min()
}

/// The least number of Phyrexian symbols (at least 1) `player` must pay with 2 life each to
/// pay the mana cost of `a` on `slot`, or `None` if no such life payment makes it payable. The cost
/// with all of them paid with mana was checked already ([`activation_mana_payable`]). The rest of
/// the cost is checked against the player's mana alone: no card with Phyrexian mana in an
/// ability's cost also pays part of that cost with objects.
#[cold]
#[inline(never)]
fn plain_symbols<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    a: &Ability,
    x: u64,
) -> Option<u8> {
    let symbols = own_mana_cost::of(s, t, player, Some(s.object_ref(slot)), a).phyrexian();
    let spent = spent_by_cost(s, t, slot, a);
    (1..=mana::life_symbols(s, t, player, symbols)).find(|&life| {
        let Ok(cost) = activation_mana_at(s, t, player, slot, a, x, life) else {
            return false;
        };
        mana::payable(
            s,
            t,
            player,
            crate::continuous::rule_change::spends_for_anything(s, t, player).matched(cost),
            spent,
            spare_moved(mana::Paying::NOTHING, t, slot, a, None)
                .owing_all(owed::of_cost(t, a.cost(), x).and_life(2 * u16::from(life)))
                .activating_ability(a)
                .beginning(s, t, slot)
                .snowy(t, a),
        )
        .unwrap_or(false)
    })
}

/// The least life `player` must pay for symbols in the cost of activating `ability` on `slot`
/// with the mana they have now (see CR 107.4f).
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads an activated ability by its place on the face `activated` names"
)]
pub(in crate::casting::legal) fn activation_life<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: ObjectAbility,
) -> u8 {
    let Some((source, index)) = activated(s, t, slot, ability) else {
        return 0;
    };
    let a = source.face(t).ability(index);
    if own_mana_cost::of(s, t, player, Some(s.object_ref(slot)), a).phyrexian() == 0
        && !color_for_life::possible(t)
    {
        return 0;
    }
    let now = Situation::<L, false>::of(player);
    let x = a.least_x().into();
    if activation_mana_payable(s, t, &now, slot, ability, a, x) {
        return 0;
    }
    least_symbols(s, t, &now, slot, ability, a, x).map_or(0, |symbols| symbols.saturating_mul(2))
}
