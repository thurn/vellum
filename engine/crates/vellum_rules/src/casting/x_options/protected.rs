//! The values of X that leave a spell a target that has no protection from its mana value.
//!
//! Implements: none. Protection is in `crate::replacement::protection`.

use vellum_card::{AbilityKind, ModePicks};

use super::{Itself, specs_fillable, targetable, top};
use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::state::{StackEntry, StackItem, State};
use crate::table::GameTable;
use vellum_kernel::{Number as _, UnsignedNumber as _};

/// `found`, the values of X that `player` can pay for the spell `entry`, without those that leave
/// it, or the modes `picks` of a modal one, no legal target ([`targets_beside_protection`]). The legal values may have gaps: a creature
/// with protection from odd mana values can be the target of every second one. Where `found`
/// leaves out some values and its greatest is taken out, the greatest legal one below is offered
/// in its place.
#[cold]
#[inline(never)]
pub(super) fn without_protected<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    entry: &StackEntry<L>,
    picks: ModePicks,
    found: L::Queue<Opt<L>, OPTIONS>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let legal = |x| targets_beside_protection(s, t, player, entry, picks, x);
    let values: Vec<u64> = (found.iter())
        .filter_map(|option| {
            if let Opt::Number(x) = option {
                Some(x.to_u64())
            } else {
                None
            }
        })
        .collect();
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    let number = |x| {
        L::Count::try_from_u64(x)
            .map(Opt::Number)
            .ok_or_else(Full::here)
    };
    let mut before = None;
    for (at, &x) in values.iter().enumerate() {
        if legal(x) {
            out.push(number(x)?)?;
        } else if at + 1 == values.len()
            && let Some(before) = before
            && let Some(below) = (before + 1..x).rev().find(|&x| legal(x))
        {
            out.push(number(below)?)?;
        }
        before = Some(x);
    }
    Ok(out)
}

/// Whether the spell `entry` still has its required targets with this X. Its X is part of its mana
/// value (see [CR 202.3e]): "X is treated as the number chosen for it while the object is on the
/// stack", and a permanent can have protection from a mana value, as Mistmeadow Skulk has.
///
/// [CR 202.3e]: https://yawgatog.com/resources/magic-rules/#R2023e
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn targets_beside_protection<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    entry: &StackEntry<L>,
    picks: ModePicks,
    x: u64,
) -> bool {
    let (StackItem::Spell { card, face, .. }, Some(count)) =
        (entry.item, L::Count::try_from_u64(x))
    else {
        return true;
    };
    let mut probe = s.clone();
    probe.announce_x(count);
    let itself = Itself::top(top(&probe));
    (t.def(card).face(face).abilities.iter())
        .filter(|ability| ability.kind() == AbilityKind::Spell)
        .all(|ability| match ability.modes() {
            Some(modal) => (modal.chosen(picks))
                .all(|mode| specs_fillable(&probe, t, mode.targets, player, itself, x, None)),
            None => targetable(&probe, t, Some(ability), player, itself, x, None),
        })
}
