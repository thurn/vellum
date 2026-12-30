//! The static abilities that deal damage to something else instead ([`Rewrite::DealtTo`],
//! [`Rewrite::DealtToItsController`], [`Rewrite::DealtToSourceController`]).
//!
//! Implements: none. The damage module declares the rule of redirection effects.

use super::super::{
    Candidate, Change, Damage, Key, Prevented, to_controller, turn_up_before_damage,
};
use super::accepts;
use crate::card::{Ability, AbilityKind, Replaced, Replacement, Rewrite};
use crate::fixed::Full;
use crate::game::Game;
use crate::layout::Layout;
use crate::replacement::event::{Recipient, ReplacementKind};
use crate::state::State;
use crate::table::GameTable;

use vellum_card::{Objects, Types};

/// Whether a permanent now has a static ability that deals damage to a permanent instead
/// ([`Rewrite::DealtTo`]), whoever the damage would be dealt to: the damage of one time is then
/// replaced before any of it is dealt, so that one source's damage to one permanent is one
/// amount. Out of line: only a game with a permanent that replaces damage asks.
#[cold]
#[inline(never)]
pub(crate) fn redirects<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    if !(s.replacing()).is_some_and(|r| r.replaces(ReplacementKind::Damage)) {
        return false;
    }
    let redirects = |_, a: &Ability, r: &Replacement| {
        (a.kind() == AbilityKind::Replacement
            && matches!(
                r.rewrite,
                Rewrite::DealtTo(_)
                    | Rewrite::DealtToItsController
                    | Rewrite::DealtToSourceController
            ))
        .then_some(())
    };
    crate::replacement::replacements(s, t, ReplacementKind::Damage, redirects)
        .next()
        .is_some()
}

/// Adds the static abilities that deal the damage `p` to a permanent instead
/// ([`Rewrite::DealtTo`]): "All damage that would be dealt to you is dealt to enchanted creature
/// instead", "All damage that would be dealt to you and other permanents you control is dealt to
/// this creature instead"; or to the controller of the permanent it would be dealt to
/// or of its source ([`to_controller`]). One that names no permanent on the battlefield does not apply (see
/// CR 614.9), nor one that names the permanent the damage would be dealt to already. They are no
/// prevention effects, so they apply to damage that can't be prevented too. Out of line: only a
/// game with such a card or another damage replacement comes here.
#[cold]
#[inline(never)]
pub(in crate::replacement::damage) fn redirected<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    p: &Damage<L>,
    add: &mut impl FnMut(Candidate<L::Slot>) -> Result<(), Full>,
) -> Result<(), Full> {
    let redirects = |_, a: &Ability, r: &Replacement| {
        let redirects = matches!(
            r.rewrite,
            Rewrite::DealtTo(_) | Rewrite::DealtToItsController | Rewrite::DealtToSourceController
        );
        (redirects && a.kind() == AbilityKind::Replacement).then_some((r.replaces, r.rewrite))
    };
    for (slot, ability, a, (replaces, rewrite)) in
        crate::replacement::replacements(s, t, ReplacementKind::Damage, redirects)
    {
        let applies = match (replaces, p.to) {
            (Replaced::DamageTo(players), Recipient::Player(player)) => {
                crate::filter::is_for(&players, player, s.controller(slot))
            }
            (Replaced::Damage(matching), _) => accepts(s, t, matching, slot, p),
            _ => false,
        };
        if !applies {
            continue;
        }
        let Rewrite::DealtTo(to) = rewrite else {
            if let Some(candidate) = to_controller::candidate(s, p, rewrite, (slot, ability)) {
                crate::coverage::hit(a);
                add(candidate)?;
            }
            continue;
        };
        let to_this = matches!(to, Objects::This);
        let Some(host) = redirected_to(s, slot, to_this) else {
            continue;
        };
        if matches!(p.to, Recipient::Permanent(r) if r.slot == host) {
            continue;
        }
        crate::coverage::hit(a);
        add(Candidate {
            key: Key::Ability(slot, ability),
            change: Change::RedirectTo { to_this },
            at: 0,
            shown: Some(slot),
        })?;
    }
    Ok(())
}

/// The permanent the redirection of the permanent in `slot` names: that permanent, or the one
/// it is attached to, while it is one that damage can be dealt to ([CR 614.9]): "If one of those
/// permanents is no longer on the battlefield when the damage would be redirected, or is no
/// longer a battle, creature, or planeswalker when the damage would be redirected, the effect
/// does nothing."
///
/// [CR 614.9]: https://yawgatog.com/resources/magic-rules/#R6149
pub(in crate::replacement::damage) fn redirected_to<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    to_this: bool,
) -> Option<L::Slot> {
    if to_this {
        Some(slot)
    } else {
        s.object(slot).attached_to()
    }
    .filter(|&host| {
        s.object(host).on_battlefield()
            && s.derived(host).types.intersects(
                Types::CREATURE
                    .union(Types::PLANESWALKER)
                    .union(Types::BATTLE),
            )
    })
}

/// A redirection effect deals "the same damage ... to another battle, creature, planeswalker,
/// or player" (CR 614.9). A resolved effect remembers the permanent that was chosen.
pub(in crate::replacement::damage) fn redirect<L: Layout>(
    game: &mut Game<'_, L>,
    p: &mut Damage<L>,
    candidate: Candidate<L::Slot>,
    counters: &Prevented<L>,
) -> Result<(), Full> {
    // "... is dealt to you instead", of a resolved effect.
    if let (Key::RedirectToPlayer(_, player), Change::RedirectToChosen) =
        (candidate.key, candidate.change)
    {
        p.to = Recipient::Player(player);
        p.shielded = counters.shielded(p.to);
        return Ok(());
    }
    let to = match (candidate.key, candidate.change) {
        (Key::Redirect(_, chosen), Change::RedirectToChosen) => chosen,
        (Key::Ability(source, _), Change::RedirectTo { to_this }) => {
            let Some(host) = redirected_to(game.state(), source, to_this) else {
                return Ok(());
            };
            host
        }
        _ => unreachable!("only a redirection changes the recipient"),
    };
    p.to = Recipient::Permanent(game.state().object_ref(to));
    p.shielded = counters.shielded(p.to);
    if game.table().can(crate::table::Capability::Morph) {
        turn_up_before_damage(game, p)?;
    }
    Ok(())
}
