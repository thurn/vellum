//! Whether a player can pay the costs with {S} of their permanents' abilities, by counting.
//!
//! Implements: none. Checks the payments of CR 107.4h, which `mana::snow` implements.

use super::check;
use super::payment::{units_without, uses_sequences};
use crate::bitboard::Bitboard;
use crate::card::{AbilityKind, ManaCost, Supertypes};
use crate::ids::Seat;
use crate::invariants::{At, Violation};
use crate::layout::Layout;
use crate::mana::{self, Funds, Paying};
use crate::state::State;
use crate::table::{Capability, GameTable};

/// Whether each activated ability of `player`'s permanents that costs {S} beside generic mana is
/// payable exactly where the player has enough mana, and enough of it is from snow permanents. A
/// game with a source that needs the order of the activations is not checked.
pub(super) fn check_abilities<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    funds: &Funds<L>,
) -> Result<(), Violation> {
    if !t.can(Capability::MarksMana) || uses_sequences(t) {
        return Ok(());
    }
    let mine = |&slot: &L::Slot| s.controller(slot) == player;
    let not_snow = (s.battlefield().iter().copied().filter(mine))
        .filter(|&slot| !s.supertypes(t, slot).intersects(Supertypes::SNOW))
        .fold(Bitboard::EMPTY, |others, slot| {
            others | Bitboard::single(slot)
        });
    let none = Bitboard::EMPTY;
    let (Some(all), Some(of_snow)) = (
        units_without(s, t, player, none),
        units_without(s, t, player, not_snow),
    ) else {
        return Ok(());
    };
    let pool = s.player(player).mana().amounts();
    let pool = pool
        .map(vellum_kernel::UnsignedNumber::to_u64)
        .iter()
        .sum::<u64>();
    let restricted = s.player(player).remembered_mana();
    if !restricted.is_empty() {
        return Ok(());
    }
    let count = |units: usize| u64::try_from(units).unwrap_or(u64::MAX);
    let snow = count(of_snow.len()) - pool + s.player(player).snow_mana(t);
    for &slot in s.battlefield().iter().filter(|slot| mine(slot)) {
        for (_, a) in s.abilities(t, slot) {
            let cost = ManaCost {
                x: 0,
                ..a.cost().mana
            };
            if a.kind() != AbilityKind::Activated || cost.snow() == 0 {
                continue;
            }
            let expected = count(all.len()) >= cost.total(0) && snow >= cost.snow().into();
            let at = Some(At::Player(player));
            let paying = Paying::NOTHING.snowy(t, a);
            check(
                funds.pays_for(s, t, cost, none, paying) == expected,
                "the cached funds disagree with the reference for a cost with {S}",
                at,
            )?;
            for greedy in [false, true] {
                let sink = &mut crate::replacement::event::Sink::off();
                if let Ok(plans) = mana::plans(s, t, sink, player, cost, none, greedy, paying) {
                    check(
                        plans.is_empty() != expected,
                        "the payment solver disagrees with the reference for a cost with {S}",
                        at,
                    )?;
                }
            }
        }
    }
    Ok(())
}
