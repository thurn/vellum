//! Noncombat damage to a stack of identical tokens whose controller has a shield that they share with
//! their permanents ([`ShieldScope::ToYours`]), or a redirection of the next damage to them
//! ([`vellum_card::Rewrite::RedirectNext`]). Each token is dealt its own damage, and each uses up
//! the shield (see CR 615.7), so the tokens are dealt it one at a time while the shield lasts. So are
//! they while a player may be dealt the damage of any creature instead
//! ([`vellum_card::Rewrite::MayBeDealtToYou`]), who is asked about each token of a stack that is not
//! too large ([`ASKED_APART`]).
//!
//! Implements: none. Splits stacks for the prevention its parent module applies.
//!
//! [`ShieldScope::ToYours`]: crate::state::ShieldScope::ToYours

use vellum_kernel::stacks::TokenMultiplicity as _;

use crate::continuous::layers;
use crate::fixed::Full;
use crate::game::Game;
use crate::layout::Layout;
use crate::replacement::Preventable;
use crate::replacement::event::Recipient;
use crate::state::ObjectRef;
use crate::zones::tokens::stack::split_one;

/// The most tokens of one stack that a player is asked about one at a time. A larger stack gets one
/// question about all of its damage, because no player answers hundreds of them and no game has room
/// for that many separate tokens.
pub(in crate::combat) const ASKED_APART: u64 = 16;

/// Deals the damage of one source to one recipient.
type Deal<'a, L> = dyn FnMut(&mut Game<'_, L>, Recipient<L>) -> Result<(), Full> + 'a;

/// Has `deal` deal the damage of a source, which may be `preventable`, to each token split from the stack `to` for as long as such a shield
/// covers the stack. The caller then deals it to what is left of the stack. One AND while no
/// resolved effect prevents or changes damage.
#[inline]
pub(super) fn deal_each<L: Layout>(
    game: &mut Game<'_, L>,
    (source, preventable): (ObjectRef<L>, Preventable),
    to: Recipient<L>,
    deal: &mut Deal<'_, L>,
) -> Result<(), Full> {
    if L::Multiplicity::SUPPORTED && game.state().has_damage_effects() {
        split_while_shared(game, (source, preventable), to, deal)?;
    }
    Ok(())
}

#[cold]
#[inline(never)]
fn split_while_shared<L: Layout>(
    game: &mut Game<'_, L>,
    (source, preventable): (ObjectRef<L>, Preventable),
    to: Recipient<L>,
    deal: &mut Deal<'_, L>,
) -> Result<(), Full> {
    let Recipient::Permanent(stack) = to else {
        return Ok(());
    };
    let apart = game.state().permanent(stack).is_some()
        && game.state().multiplicity(stack.slot) <= ASKED_APART
        && crate::replacement::may_take_damage(game.state(), game.table());
    while game.state().permanent(stack).is_some()
        && game.state().multiplicity(stack.slot) > 1
        && ((game.state()).shares_a_shield(
            game.state().controller(stack.slot),
            source,
            preventable.of(game.state(), game.table(), to),
        ) || apart)
    {
        let one = split_one(game.state, game.sink, stack.slot)?;
        let one = game.state().object_ref(one);
        deal(game, Recipient::Permanent(one))?;
        // Damage dealt as counters changes what the layers made of the token.
        layers::refresh(game.state, game.table, game.sink)?;
    }
    Ok(())
}

/// Whether `to` is a stacked token permanent (up to [`ASKED_APART`]) covered by a shared
/// prevention shield or redirection from `source`.
pub(super) fn needs_split<L: Layout>(
    s: &crate::state::State<L>,
    t: &crate::table::GameTable,
    source: ObjectRef<L>,
    preventable: Preventable,
    to: Recipient<L>,
) -> bool {
    let Recipient::Permanent(on) = to else {
        return false;
    };
    s.permanent(on).is_some()
        && s.multiplicity(on.slot) > 1
        && s.multiplicity(on.slot) <= ASKED_APART
        && s.shares_a_shield(s.controller(on.slot), source, preventable.of(s, t, to))
}

/// Splits every stacked token permanent in `targets` (up to [`ASKED_APART`]) covered by a shared
/// shield or redirection from `source`, adding the peeled tokens to `targets` so
/// `Prevented::share_limited` asks how the shield is divided among individual tokens (see CR 615.7).
#[inline]
pub(super) fn split_targets<L: Layout>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    preventable: Preventable,
    targets: &mut vellum_kernel::reference::Permanents<L>,
) -> Result<(), Full> {
    if !L::Multiplicity::SUPPORTED || !game.state().has_damage_effects() {
        return Ok(());
    }
    split_targets_cold(game, source, preventable, targets)
}

#[cold]
#[inline(never)]
fn split_targets_cold<L: Layout>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    preventable: Preventable,
    targets: &mut vellum_kernel::reference::Permanents<L>,
) -> Result<(), Full> {
    let mut slots = targets.slots();
    let mut check = *targets;
    let mut changed = false;
    while let Some(permanent) = game.state().next_permanent(&mut check) {
        let on = permanent.into();
        if needs_split(
            game.state(),
            game.table(),
            source,
            preventable,
            Recipient::Permanent(on),
        ) {
            let mut left = game.state().multiplicity(on.slot);
            while left > 1 {
                let one = split_one(game.state, game.sink, on.slot)?;
                slots.insert(one);
                left -= 1;
                changed = true;
            }
        }
    }
    if changed {
        *targets = game.state().permanents_in(slots);
    }
    Ok(())
}
