//! Mana abilities of permanents that a player other than their controller may activate, as "Remove a
//! charge counter from this enchantment: Add {C}. Any player may activate this ability" says
//! ([`Ability::any_player`]). Such a permanent is a source of each player who may activate it: a
//! payment plans it (`mana::rich`'s `shared`), and priority offers it to a player who taps ahead.
//! The mana goes to that player (see [CR 605.3a]): "A player may activate an activated mana ability
//! whenever they have priority, whenever they are casting a spell or activating an ability that
//! requires a mana payment, or whenever a rule or effect asks for a mana payment".
//!
//! Whether another player may activate one is asked of [`lets_activate`] alone. An effect that lets a
//! player tap the lands of others for mana is `mana::borrowed`'s. Nothing here
//! is read in a game whose cards have no such ability ([`possible`]). The activation steps declare the
//! rule of who may activate an ability (see CR 602.2).
//!
//! Implements: none. Finds the sources that `mana::pay` pays with.
//!
//! [CR 605.3a]: https://yawgatog.com/resources/magic-rules/#R6053a

use crate::card::{Ability, AbilityKind, ObjectAbility};
use crate::decision::{Candidates, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::state::State;
use crate::table::{Capability, GameTable};

use super::raised::is_counter_mana_now;
use super::sources::{Lock, locked};

/// Whether a card of the game has an ability that another player may activate and one with a price,
/// as every shared mana ability is.
#[inline]
pub(super) fn possible(t: &GameTable) -> bool {
    t.can(Capability::OpponentsActivate) && t.can(Capability::PricedMana)
}

/// Whether the mana ability `a` lets a player who does not control its permanent activate it.
fn lets_activate(a: &Ability) -> bool {
    a.kind() == AbilityKind::Mana && a.is_for_others()
}

/// The player who activates `a`, a mana ability of the permanent in `slot`, on its own at priority:
/// the player with priority for one that others may activate or of a land they may tap though they
/// don't control it ([`super::borrowed`]), and the permanent's controller for any other (see CR 602.2).
#[inline]
pub(super) fn activator<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    a: &Ability,
) -> Seat {
    if a.is_for_others() {
        s.turn().priority()
    } else {
        super::borrowed::activator(s, t, slot)
    }
}

/// The mana abilities that `player` can activate now of permanents they don't control, but those
/// that `lock` stops, in battlefield order.
pub(super) fn abilities<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    player: Seat,
    lock: &'a Lock<L>,
) -> impl Iterator<Item = (L::Slot, ObjectAbility, &'static Ability)> + 'a {
    s.permanents_with_derived()
        .filter(move |&(slot, d)| d.controller != player && !lock.stops(slot, d))
        .flat_map(move |(slot, _)| s.abilities(t, slot).map(move |(id, a)| (slot, id, a)))
        .filter(move |&(slot, id, a)| {
            lets_activate(a) && is_counter_mana_now(s, t, player, slot, id, a)
        })
}

/// [`super::priority::standalone_options`], and the mana abilities of other players' permanents that
/// `player` may activate, on their own or by a rule about lands ([`super::borrowed`]).
pub fn standalone_options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) {
    super::priority::standalone_options(s, t, player, out);
    if possible(t) {
        options(s, t, player, out);
    }
    if super::borrowed::applies(s, t, player) {
        super::borrowed::options(s, t, player, out);
    }
}

/// Adds to `out` an option for each mana ability that `player` can activate now of a permanent they
/// don't control: what priority offers beside the mana abilities of their own permanents
/// (`mana::standalone_options`). A list these would fill takes as many as fit, as tapping ahead is
/// never needed.
#[cold]
#[inline(never)]
fn options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) {
    let lock = locked(s, t, player);
    let sources = abilities(s, t, player, &lock)
        .map(|(slot, ..)| slot)
        .collect();
    let sources = crate::engine::collapse(s, sources);
    let _full = Candidates::<L>::extend_options(out, sources, |out, slot| -> Result<(), Full> {
        for (_, ability, _) in abilities(s, t, player, &lock).filter(|&(of, ..)| of == slot) {
            out.push(Opt::Activate { slot, ability })?;
        }
        Ok(())
    });
}
