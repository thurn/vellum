//! Prevention candidates on a permanent that prevent damage to it and put counters, remove
//! counters, or trigger ([`super::candidates`]).
//!
//! Implements: none. Parent module declares CR 615.5.

use vellum_kernel::Number as _;

use super::super::{Candidate, Change, Key};
use super::Removal;
use crate::card::{Ability, AbilityKind, ObjectAbility, Replaced, Replacement, Rewrite};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::ReplacementKind;
use crate::state::{ObjectRef, State};
use crate::table::GameTable;

/// The abilities of the permanent `to` that prevent damage to it, combat damage or not as
/// `combat` says, and put counters on it, remove them or trigger: each with its rewrite.
pub(super) fn of<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    to: ObjectRef<L>,
    combat: bool,
    preventable: bool,
) -> impl Iterator<Item = (ObjectAbility, &'static Ability, Rewrite)> + 'a {
    let puts = move |slot, a: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces: replaces @ (Replaced::DamageToThis | Replaced::NoncombatDamageToThis),
            rewrite:
                rewrite @ (Rewrite::PreventAndAddCounters(_)
                | Rewrite::PreventAndPutCounter(_)
                | Rewrite::PreventAndRemoveOneCounter(_)
                | Rewrite::PreventAlwaysAndRemoveOneCounter(_)
                | Rewrite::PreventAndRemoveCounters(..)
                | Rewrite::PreventAndRemoveUpTo(_)
                | Rewrite::PreventOnePerCounterRemoved(_)
                | Rewrite::PreventRemoveAndCreateTokens(..)
                | Rewrite::PreventRemoveAndDistribute { .. }
                | Rewrite::PreventAndTrigger(_)
                | Rewrite::PreventAndSourceControllerDraws
                | Rewrite::PreventAndGiveToOpponent
                | Rewrite::InsteadSacrificePermanents),
        } if slot == to.slot
            && a.kind() == AbilityKind::Replacement
            && (replaces == Replaced::DamageToThis || (!combat && preventable)) =>
        {
            // "While it has a +1/+1 counter on it": the counters come off once all the damage
            // dealt at the same time has been prevented, so every source finds them.
            let applies = if let Rewrite::PreventAndRemoveCounters(kind, _)
            | Rewrite::PreventRemoveAndDistribute { remove: kind, .. }
            | Rewrite::PreventAndRemoveOneCounter(kind)
            | Rewrite::PreventOnePerCounterRemoved(kind) = rewrite
            {
                !s.counters_of(slot, kind).is_zero()
            } else {
                true
            };
            applies.then_some(rewrite)
        }
        _ => None,
    };
    super::super::super::replacements(s, t, ReplacementKind::Damage, puts)
        .map(|(_, ability, a, rewrite)| (ability, a, rewrite))
}

/// Adds the abilities of the permanent `to` that prevent damage to it, and put counters on it,
/// remove them or trigger. With `prevents` unset the damage can't be prevented: the counters are
/// put or removed all the same (see CR 615.12), but nothing triggers "when damage is prevented
/// this way". An ability that counts only the damage "prevented this way", of noncombat damage
/// ([`Replaced::NoncombatDamageToThis`]), counts none of that and so isn't offered. One that has
/// permanents sacrificed instead of the damage prevents nothing, so it is offered either way.
#[cold]
#[inline(never)]
pub(in super::super) fn candidates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    to: ObjectRef<L>,
    prevents: bool,
    combat: bool,
    add: &mut impl FnMut(Candidate<L::Slot>) -> Result<(), Full>,
) -> Result<(), Full> {
    for (ability, a, rewrite) in of(s, t, to, combat, prevents) {
        let change = if let Rewrite::PreventAndAddCounters(kind) = rewrite {
            Change::PreventForCounters { kind, prevents }
        } else if let Rewrite::PreventAndPutCounter(kind) = rewrite {
            Change::PreventForCounter { kind, prevents }
        } else if let Rewrite::PreventAndRemoveCounters(kind, then) = rewrite {
            Change::PreventForRemoval {
                removes: (kind, Removal::ThatMany(then)),
                prevents,
            }
        } else if let Rewrite::PreventAndRemoveUpTo(kind) = rewrite {
            Change::PreventForRemoval {
                removes: (kind, Removal::ThatMany(None)),
                prevents,
            }
        } else if let Rewrite::PreventOnePerCounterRemoved(kind) = rewrite {
            Change::PreventForRemoval {
                removes: (kind, Removal::EachPrevented),
                prevents,
            }
        } else if let Rewrite::PreventRemoveAndCreateTokens(kind, token) = rewrite {
            Change::PreventForRemoval {
                removes: (kind, Removal::ThatManyForTokens(token)),
                prevents,
            }
        } else if let Rewrite::PreventRemoveAndDistribute { remove, give } = rewrite {
            Change::PreventForRemoval {
                removes: (remove, Removal::ThatManyForPlayers(give)),
                prevents,
            }
        } else if let Rewrite::PreventAndRemoveOneCounter(kind)
        | Rewrite::PreventAlwaysAndRemoveOneCounter(kind) = rewrite
        {
            Change::PreventForRemoval {
                removes: (kind, Removal::One),
                prevents,
            }
        } else if let (Rewrite::PreventAndTrigger(then), true) = (rewrite, prevents) {
            Change::PreventForTrigger { then }
        } else if let (Rewrite::PreventAndSourceControllerDraws, true) = (rewrite, prevents) {
            // As many as the damage prevented this way, which is none of what can't be prevented.
            Change::PreventForSourceDraw
        } else if rewrite == Rewrite::PreventAndGiveToOpponent {
            Change::PreventForControl { prevents }
        } else if rewrite == Rewrite::InsteadSacrificePermanents {
            Change::InsteadSacrifice
        } else {
            continue;
        };
        crate::coverage::hit(a);
        add(Candidate {
            key: Key::Ability(to.slot, ability),
            change,
            at: 0,
            shown: Some(to.slot),
        })?;
    }
    Ok(())
}
