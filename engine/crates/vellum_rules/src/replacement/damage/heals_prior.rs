//! Damage that heals the permanent it is dealt to of the damage marked on it before
//! ([`Rewrite::DealAndClearPriorDamage`]).
//!
//! Implements: none. Part of the replacement of damage that the damage module declares.

use super::{Damage, Prevented};
use crate::card::{Ability, AbilityKind, Replaced, Replacement, Rewrite};
use crate::game::Game;
use crate::layout::Layout;
use crate::replacement::event::{Recipient, ReplacementKind};
use crate::state::State;
use crate::table::{Capability, GameTable};

/// Heals the permanent that `p` would be dealt to, if an ability of its own says so. Several
/// sources may deal it damage at the same time, which is one event (see CR 510.2), so it is healed
/// for the first of them only and keeps the damage of the others: `together` notes that it was.
///
/// It applies ahead of every other effect on the damage, and its controller is not asked for an
/// order (see CR 616.1). What the other effects do reads the amount and not what is marked, and
/// one that leaves no damage would leave nothing for this to apply to, so healing first is the
/// order that the controller wants. The tokens of a stack are healed together.
#[inline]
pub(super) fn apply<L: Layout>(game: &mut Game<'_, L>, p: &Damage<L>, together: &mut Prevented<L>) {
    if game.table().can(Capability::HealsPriorDamage) {
        heal(game, p, together);
    }
}

/// [`apply`] in a game with a card that says so.
#[cold]
#[inline(never)]
fn heal<L: Layout>(game: &mut Game<'_, L>, p: &Damage<L>, together: &mut Prevented<L>) {
    let Recipient::Permanent(to) = p.to else {
        return;
    };
    let (s, t) = (game.state(), game.table());
    let Some(permanent) = s.permanent(to) else {
        return;
    };
    if together.has_healed(to) || !heals_prior(s, t, to.slot) {
        return;
    }
    game.state.heal_damage(permanent);
    together.healed(to);
}

/// Whether damage dealt to the permanent in `slot` heals it of the damage marked on it before, by an
/// ability of its own that is in force. One test in a game with no such card.
#[inline]
pub(crate) fn heals_prior<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    t.can(Capability::HealsPriorDamage) && has_ability(s, t, slot)
}

#[cold]
#[inline(never)]
fn has_ability<L: Layout>(s: &State<L>, t: &GameTable, on: L::Slot) -> bool {
    let heals = |slot, a: &Ability, r: &Replacement| {
        (slot == on
            && a.kind() == AbilityKind::Replacement
            && r.replaces == Replaced::DamageToThis
            && r.rewrite == Rewrite::DealAndClearPriorDamage)
            .then_some(())
    };
    let found = crate::replacement::replacements(s, t, ReplacementKind::Damage, heals).next();
    found.is_some_and(|(_, _, ability, ())| {
        crate::coverage::hit(ability);
        true
    })
}
