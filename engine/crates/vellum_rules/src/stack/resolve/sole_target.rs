//! What a resolving instant or sorcery remembers of its targets, for "whenever an instant or
//! sorcery spell you control that targets only a single creature deals damage to that creature"
//! ([`vellum_card::DealtTo::SoleTarget`]).
//!
//! Implements: none. Reads the targets as CR 115.9c says, which `vellum_kernel`'s filters declare.

use vellum_kernel::memos::{LinkKind, Memo};

use crate::fixed::Full;
use crate::layout::{Layout, Queue as _};
use crate::state::{StackEntry, State};

/// Has the resolving spell of `entry` remember the one object that every target chosen for it is
/// ([`Memo::SoleTarget`]), if there is one. Its stack entry is gone by the time it deals damage.
/// The number of targets is that "of different objects or players that were chosen as targets",
/// "not the number of those objects or players that are currently legal targets" (see
/// CR 115.9c): a player and a creature that has left each count.
///
/// The memo ends as the spell leaves the stack, so damage dealt later by the card is no damage of
/// this spell. A batch of copies that resolves together never comes here, and needs no memo: a
/// game with an ability that hears damage resolves each copy that deals damage alone
/// ([`crate::stack::batch`]).
#[cold]
#[inline(never)]
pub(super) fn remember<L: Layout>(s: &mut State<L>, entry: &StackEntry<L>) -> Result<(), Full> {
    let Some(spell) = entry.spell() else {
        return Ok(());
    };
    let mut targets = entry
        .targets
        .as_slice()
        .iter()
        .map(|target| target.as_object());
    let Some(Some(sole)) = targets.next() else {
        return Ok(());
    };
    if targets.any(|other| other != Some(sole)) {
        return Ok(());
    }
    s.remember(spell.slot, Memo::linked(LinkKind::SoleTarget, sole))
}

/// Has the resolving spell of `entry` remember each object it targets
/// ([`Memo::ResolvingTarget`]), as [`remember`] does for a sole one, for "damage dealt by spells
/// that target it" (see CR 115.9b).
#[cold]
#[inline(never)]
pub(super) fn remember_each<L: Layout>(
    s: &mut State<L>,
    entry: &StackEntry<L>,
) -> Result<(), Full> {
    let Some(spell) = entry.spell() else {
        return Ok(());
    };
    for target in entry.targets.as_slice() {
        if let Some(object) = target.as_object()
            && !s.resolving_spell_targets(spell, object)
        {
            s.remember(spell.slot, Memo::linked(LinkKind::ResolvingTarget, object))?;
        }
    }
    Ok(())
}
