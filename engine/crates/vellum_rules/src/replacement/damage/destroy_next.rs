//! The next damage to one permanent destroys it instead ([`Rewrite::DestroyInsteadOnce`]): "The next
//! time damage would be dealt to target creature this turn, destroy that creature instead."
//!
//! Implements: none. The damage module applies it with the other replacements of damage.
//!
//! [`Rewrite::DestroyInsteadOnce`]: vellum_card::Rewrite::DestroyInsteadOnce

use vellum_card::{DamageMatch, Filter, Objects, Recipients, Words};

use super::lasting::stored;
use super::{Candidate, Change, Damage, Key, Prevented, accepts_source, shown_of};
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, UnsignedNumber as _};
use crate::replacement::event::Recipient;
use crate::state::{Continuous, DamageEffectAt, State, Subject};
use crate::table::GameTable;

/// Starts the effect on the permanent `matching.to` names. If it is no legal target on the
/// battlefield as the instruction resolves, nothing starts (see CR 608.2b).
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    matching: &'static DamageMatch,
    duration: vellum_card::Duration,
) -> Result<Outcome<L>, Stop> {
    let Some(Recipients::Permanents(of @ Objects::Target(_))) = matching.to else {
        return Ok(Outcome::NOTHING);
    };
    let Some(slot) = run.scene().objects(of).sole() else {
        return Ok(Outcome::NOTHING);
    };
    if !run.state().object(slot).on_battlefield() {
        return Ok(Outcome::NOTHING);
    }
    let on = Subject::Object(run.state().object_ref(slot));
    let (stored, duration) = stored(run, matching, duration, 0);
    let (game, resolution) = run.resolving();
    let effect = stored.with_colors(resolution.words(game).color_changes());
    continuous::start(game, resolution, Continuous::DamageTo(on, effect), duration)?;
    Ok(Outcome::acted_on(run.state(), Bitboard::single(slot)))
}

/// The effect `at` if it applies to `p`: damage to the permanent it is on, of the kind and from a
/// source that `matching` accepts. It prevents nothing, so it applies to damage that can't be
/// prevented too (see CR 614.1a).
pub(super) fn candidate<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    at: &DamageEffectAt<L>,
    matching: &DamageMatch,
    p: &Damage<L>,
) -> Result<Option<Candidate<L::Slot>>, Full> {
    let on = at.to.map(Recipient::Permanent);
    let you = at.effect.controller;
    let applies = on == Some(p.to)
        && matching.combat.is_none_or(|combat| combat == p.combat)
        && (matching.source == Filter::Any || {
            let words = Words::of_color_changes(at.effect.colors);
            accepts_source(s, t, matching.source, p.source, you, &words)
        });
    if !applies {
        return Ok(None);
    }
    Ok(Some(Candidate {
        key: Key::Shield(at.timestamp),
        change: Change::DestroyInstead,
        at: at.at,
        shown: shown_of(s, t, at.source, Some(you))?,
    }))
}

/// Uses up the effect that began at `timestamp` for the damage `p`, whose permanent is destroyed once the
/// damage dealt at that time has been ([`Prevented::put`]), and returns how much of `p` is left. It
/// replaces what one source would deal: of a stack of tokens that deal `p` together, one token's
/// damage. The rest of them deal theirs.
pub(super) fn apply<L: Layout>(
    s: &mut State<L>,
    p: &Damage<L>,
    timestamp: u16,
    counters: &mut Prevented<L>,
) -> Result<L::Count, Full> {
    s.end_damage_effect(timestamp);
    if let Recipient::Permanent(on) = p.to {
        counters.destroy(on);
    }
    let sources = counters.sources();
    if sources <= 1 {
        return Ok(L::Count::default());
    }
    counters.of_stack(sources - 1);
    let each = p.amount.to_u64().div_ceil(sources);
    let left = p.amount.to_u64() - each.min(p.amount.to_u64());
    <L::Count as vellum_kernel::Number>::try_from_u64(left).ok_or_else(Full::here)
}
