//! All damage from a chosen source to one permanent dealt to another permanent instead
//! ([`Rewrite::RedirectAllFrom`]): "All damage that would be dealt this turn to target creature
//! you control by a source of your choice is dealt to another target creature instead."
//!
//! Implements: none. The damage module declares the rule of redirection effects.
//!
//! [`Rewrite::RedirectAllFrom`]: vellum_card::Rewrite::RedirectAllFrom

use vellum_card::{DamageMatch, Objects, Recipients};

use super::lasting::stored;
use super::modifiers::redirected_to;
use super::{Candidate, Change, Damage, Key, shown};
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::event::Recipient;
use crate::state::{Continuous, DamageEffectAt, State, Subject};
use crate::table::GameTable;

/// Starts the redirection of all damage from a chosen source to the permanent `matching.to` names
/// to the permanent `to` names instead (see [CR 614.9]). If either permanent is not a legal target
/// on the battlefield as the instruction resolves, nothing starts (see [CR 608.2b]). The source is
/// chosen on resolution (see [CR 609.7a]): "The source is chosen when the effect is created."
///
/// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
/// [CR 609.7a]: https://yawgatog.com/resources/magic-rules/#R6097a
/// [CR 614.9]: https://yawgatog.com/resources/magic-rules/#R6149
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    matching: &'static DamageMatch,
    to: Objects,
    duration: vellum_card::Duration,
) -> Result<Outcome<L>, Stop> {
    let Some(Recipients::Permanents(from_objects)) = matching.to else {
        return Ok(Outcome::NOTHING);
    };
    // "This" may still name a stack here, and the effect then keeps the whole slot.
    let Some(protected_slot) = run.scene().objects(from_objects).one_per_stack().sole() else {
        return Ok(Outcome::NOTHING);
    };
    if !run.state().object(protected_slot).on_battlefield() {
        return Ok(Outcome::NOTHING);
    }
    let Some(to_slot) = run.scene().objects(to).one_per_stack().sole() else {
        return Ok(Outcome::NOTHING);
    };
    if !run.state().object(to_slot).on_battlefield() {
        return Ok(Outcome::NOTHING);
    }
    let source = crate::combat::damage::shields::choose_source(run, &matching.source)?;
    if source.is_none() {
        return Ok(Outcome::NOTHING);
    }
    let protected = run.state().object_ref(protected_slot);
    let target = Subject::Object(run.state().object_ref(to_slot));
    let (stored, duration) = stored(run, matching, duration, 0);
    let (game, resolution) = run.resolving();
    let words = resolution.kept_words(game)?;
    let effect = stored
        .with_words(words)
        .with_from(source)
        .with_protected(protected);
    continuous::start(
        game,
        resolution,
        Continuous::DamageTo(target, effect),
        duration,
    )?;
    Ok(Outcome::of(Bitboard::EMPTY, 1)?)
}

/// The redirection `at` if it applies to `p`: the damage is from the chosen source, to the
/// protected permanent, and `at.to` is still on the battlefield as a battle, creature, or
/// planeswalker (see [CR 614.9]). Damage already going to `at.to` needs no redirection.
///
/// [CR 614.9]: https://yawgatog.com/resources/magic-rules/#R6149
pub(super) fn candidate<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    at: &DamageEffectAt<L>,
    p: &Damage<L>,
) -> Result<Option<Candidate<L::Slot>>, Full> {
    if !at.effect.from().is_none_or(|from| from == p.source) {
        return Ok(None);
    }
    let Some(protected) = at.effect.protected() else {
        return Ok(None);
    };
    if p.to != Recipient::Permanent(protected) || !s.is_current(protected) {
        return Ok(None);
    }
    let Some(to) = at.to else {
        return Ok(None);
    };
    let Some(slot) = s
        .is_current(to)
        .then_some(to.slot)
        .and_then(|slot| redirected_to(s, slot, true))
    else {
        return Ok(None);
    };
    if matches!(p.to, Recipient::Permanent(r) if r.slot == slot) {
        return Ok(None);
    }
    Ok(Some(Candidate {
        key: Key::Redirect(at.timestamp, slot),
        change: Change::RedirectToChosen,
        at: 0,
        shown: shown(s, t, at.source)?.or(Some(slot)),
    }))
}
