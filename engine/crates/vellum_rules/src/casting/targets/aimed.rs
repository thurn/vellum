//! What the targets an activated ability may choose add to what it costs, before they are
//! chosen, as "Abilities your opponents activate that target a Merfolk you control cost {2} more
//! to activate." does.
//!
//! Implements: none. Finds the least an activation's targets can add to its cost.

use vellum_card::{Modal, ModeIx, ModePicks};

use crate::card::{Ability, TargetSpec};
use crate::continuous::ability_cost::{aimed_increase, any_aimed_increase};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Casting, StackEntry, State};
use crate::table::GameTable;

use super::super::costs::Payability;
use super::Itself;

/// The least generic mana that increases read from the targets add to activating `ability` of
/// the object in `slot`, over the legal choices of its required targets: what each spec adds at
/// least, the most of them, and for a modal ability that of its cheapest mode. 0, and no search,
/// in a game whose cards make no such increase.
#[cold]
#[inline(never)]
pub(in crate::casting) fn least_increase<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: &Ability,
) -> u32 {
    if !any_aimed_increase(t) {
        return 0;
    }
    let of = |specs| least_of_specs(s, t, player, slot, ability, specs);
    match ability.modes() {
        Some(modal) => (modal.modes.iter())
            .map(|mode| of(mode.targets))
            .min()
            .unwrap_or(0),
        None => of(ability.targets()),
    }
}

/// [`least_increase`] of the targets `specs` of `ability`.
fn least_of_specs<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: &Ability,
    specs: &[TargetSpec],
) -> u32 {
    let source = Some(s.object_ref(slot));
    let words = s.words_of(slot);
    let increase = |spec: &TargetSpec| {
        let needed = usize::try_from(spec.required_at(0)).unwrap_or(usize::MAX);
        if needed == 0 {
            return 0;
        }
        let set =
            super::candidates_through(s, t, spec, player, Itself::default(), 0, source, words);
        // A player or an ability on the stack is no permanent, so it adds nothing.
        if !set.players.is_empty() || set.abilities != 0 {
            return 0;
        }
        let mut increases: Vec<u32> = (set.objects.sorted(|slot| slot).into_iter())
            .map(|target| aimed_increase(s, t, player, slot, ability, &[target]))
            .collect();
        increases.sort_unstable();
        increases.get(needed - 1).copied().unwrap_or(0)
    };
    specs.iter().map(increase).max().unwrap_or(0)
}

/// Whether the caster can pay the activation on top of the stack with the modes `picks`, once
/// the least that their targets can add is added.
#[cold]
#[inline(never)]
pub(in crate::casting) fn picked_modes_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    modal: &Modal,
    picks: ModePicks,
) -> Result<bool, Full> {
    let (Some(ability), Some(source)) = (entry.ability_in(t), entry.source()) else {
        return Ok(true);
    };
    let more = (0u8..)
        .zip(modal.modes)
        .filter(|&(i, _)| picks.count(ModeIx::new(i)) > 0)
        .map(|(_, mode)| least_of_specs(s, t, c.player, source.slot, ability, mode.targets))
        .max()
        .unwrap_or(0);
    let c = &super::super::costs::with_aimed_increase(s, t, c, more)?;
    let cost = super::super::costs::total_cost(s, t, entry, c)?;
    Payability::of(s, t, entry).covers(s, t, c, entry, cost)
}
