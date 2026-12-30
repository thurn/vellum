//! Whether a prevention or a replacement of damage helps or harms a target.

use super::{ToneAcc, is_target_obj, is_target_recipient, tone_if};
use crate::continuous::{DamageMatch, Rewrite};
use crate::effect::{Prevention, Recipients};
use crate::index::SpecIx;
use crate::target::TargetTone;

/// The tone for `target` of a prevention of damage to or by `to`. With `deals`, something follows
/// when damage is prevented, and a target that is not among `to` is the one dealt that damage.
/// With [`Prevention::AllFrom`], the named source is prevented from dealing damage.
pub(super) fn tone(to: Recipients, prevention: Prevention, deals: bool, target: SpecIx) -> ToneAcc {
    if is_target_recipient(to, target) {
        ToneAcc::One(TargetTone::Beneficial)
    } else if let Prevention::AllFrom(source) | Prevention::NextFrom(_, source) = prevention
        && is_target_obj(source, target)
    {
        ToneAcc::One(TargetTone::Harmful)
    } else {
        tone_if(deals, TargetTone::Harmful)
    }
}

/// The tone for `target` of an [`crate::Effect::ReplaceDamage`] about the damage `matching`: what is
/// dealt the damage instead, or is destroyed by it, is harmed, and what would have been dealt all of
/// it from one source is helped.
pub(super) fn replacing(matching: &DamageMatch, rewrite: Rewrite, target: SpecIx) -> ToneAcc {
    let would_be_dealt = (matching.to).is_some_and(|to| is_target_recipient(to, target));
    if let Rewrite::RedirectNext { to, .. } | Rewrite::RedirectNextEvent { to, .. } = rewrite {
        tone_if(would_be_dealt, TargetTone::Beneficial).merge(tone_if(
            is_target_recipient(to, target),
            TargetTone::Harmful,
        ))
    } else if let Rewrite::DealtTo(to) = rewrite {
        // "... by target attacking creature is dealt to this creature instead" spoils its attack.
        let dealer =
            matches!(matching.source, crate::Filter::OneOf(&of) if is_target_obj(of, target));
        tone_if(is_target_obj(to, target) || dealer, TargetTone::Harmful)
    } else if let Rewrite::RedirectAllFrom { to } = rewrite {
        tone_if(would_be_dealt, TargetTone::Beneficial)
            .merge(tone_if(is_target_obj(to, target), TargetTone::Harmful))
    } else if rewrite == Rewrite::RedirectAllToController {
        let dealer =
            matches!(matching.source, crate::Filter::OneOf(&of) if is_target_obj(of, target));
        tone_if(dealer, TargetTone::Harmful)
    } else if let Rewrite::DealtToPlayer(_) = rewrite {
        tone_if(would_be_dealt, TargetTone::Beneficial)
    } else if rewrite == Rewrite::DestroyInsteadOnce {
        tone_if(would_be_dealt, TargetTone::Harmful)
    } else {
        ToneAcc::None
    }
}
