//! Whether an activation whose cost has Phyrexian symbols can be paid with some of them paid
//! with life, and how much life that takes (see CR 107.4f).
//!
//! Implements: none. The payment itself is `casting::phyrexian`'s.

use crate::card::{Ability, FaceIx, ObjectAbility};
use crate::decision::Opt;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::mana;
use crate::state::State;
use crate::table::{Capability, GameTable};

use super::super::owed;
use super::super::timing::activated;
use super::activation::activation_mana_payable;
use super::{From, Situation, Ways, phyrexian_cast_symbols, spent_by_cost};

/// Whether `player` can pay the mana cost of `a`, an ability of the object in `slot`, once some
/// of its Phyrexian symbols, as many as their life allows, are paid with 2 life each (see
/// CR 107.4f). The cost with all of them paid with mana was checked already
/// ([`activation_mana_payable`]). The rest of the cost is checked against the player's mana
/// alone: no card with Phyrexian mana in an ability's cost also pays part of that cost with
/// objects or is under a rule about the colors an activation spends.
#[cold]
#[inline(never)]
pub(super) fn phyrexian_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    a: &Ability,
) -> bool {
    phyrexian_symbols(s, t, player, slot, a).is_some()
}

/// The least number of Phyrexian symbols (at least 1) `player` must pay with 2 life each to
/// pay the mana cost of `a` on `slot`, or `None` if no such life payment makes it payable.
#[cold]
#[inline(never)]
fn phyrexian_symbols<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    a: &Ability,
) -> Option<u8> {
    let symbols = crate::casting::own_mana_cost::of(s, t, Some(slot), a).phyrexian();
    let spent = spent_by_cost(slot, a);
    (1..=mana::life_symbols(s, t, player, symbols)).find(|&life| {
        let mana = crate::casting::costs::activation_mana_at;
        let Ok(cost) = mana(s, t, player, slot, a, a.least_x().into(), life) else {
            return false;
        };
        mana::payable(
            s,
            t,
            player,
            cost,
            spent,
            mana::Paying::NOTHING
                .owing(
                    owed::of_cost(t, a.cost(), a.least_x().into())
                        .saturating_add(2 * u16::from(life)),
                )
                .activating_ability(a),
        )
        .unwrap_or(false)
    })
}

/// The least life `player` must pay for Phyrexian symbols in the cost of activating `ability`
/// on `slot` with the mana they have now (see CR 107.4f).
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads an activated ability by its place on the face `activated` names"
)]
fn phyrexian_activation_life<L: Layout>(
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
    if crate::casting::own_mana_cost::of(s, t, Some(slot), a).phyrexian() == 0 {
        return 0;
    }
    let now = Situation::<L, false>::of(player);
    if activation_mana_payable(s, t, &now, slot, ability, a, a.least_x().into()) {
        return 0;
    }
    phyrexian_symbols(s, t, player, slot, a).map_or(0, |symbols| 2 * symbols)
}

/// The least life `player` must pay for Phyrexian mana symbols to take `option` (a cast or an
/// activation) with the mana they have now (see CR 107.4f). Reads only `player`'s own mana,
/// life and the card's cost, which `player` may see.
#[cold]
#[inline(never)]
pub fn phyrexian_least_life<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    option: Opt<L>,
) -> u8 {
    if !t.can(Capability::Phyrexian) {
        return 0;
    }
    match option {
        Opt::Cast { slot, face, costs } => {
            let mut ways = Ways::of(s, t, player, slot, From::Priority);
            if ways.on_adventure && face == FaceIx::BACK {
                ways = ways.back(s, t, player, slot);
            }
            let free = costs.is_free() || ways.free;
            let now = Situation::<L, false>::of(player);
            phyrexian_cast_symbols(s, t, &now, slot, face, costs, ways.increase, free, None, 0)
                .map_or(0, |symbols| 2 * symbols)
        }
        Opt::Activate { slot, ability } => phyrexian_activation_life(s, t, player, slot, ability),
        Opt::Pass
        | Opt::PlayLand(_)
        | Opt::Play
        | Opt::Draw
        | Opt::Keep
        | Opt::Mulligan
        | Opt::Trigger(_)
        | Opt::Yes
        | Opt::No
        | Opt::Done
        | Opt::Attack { .. }
        | Opt::AttackAll(_)
        | Opt::Defender(_)
        | Opt::AttackPlayer(_)
        | Opt::Block(_)
        | Opt::Lethal(_)
        | Opt::Mana { .. }
        | Opt::Pool(_)
        | Opt::Number(_)
        | Opt::Plan(_)
        | Opt::Player(_)
        | Opt::Ability(_)
        | Opt::Object(_)
        | Opt::TurnFaceUp(_)
        | Opt::Unlock { .. }
        | Opt::Companion
        | Opt::ConvokeHybrid { .. }
        | Opt::FreeMulligan => 0,
    }
}
