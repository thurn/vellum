//! The tone of attaching an Aura or Equipment to what an instruction names, and of what it does
//! there.

use super::{ToneAcc, is_target_obj, is_target_player, modifications_tone, rule_change_tone};
use crate::Face;
use crate::continuous::Rewrite;
use crate::effect::{Effect, Objects, Recipients, TransformedAttached};
use crate::index::SpecIx;
use crate::target::TargetTone;

/// An Aura put on a player the effect targets is a Curse, "attached to target opponent", and
/// returning a targeted card helps it.
pub(super) const fn returned(how: TransformedAttached, target: SpecIx) -> ToneAcc {
    if let Recipients::Players(players) = how.to
        && is_target_player(players, target)
    {
        ToneAcc::One(TargetTone::Harmful)
    } else if is_target_obj(how.cards, target) {
        ToneAcc::One(TargetTone::Beneficial)
    } else {
        ToneAcc::None
    }
}

/// Whether `effect` is attaching `Objects::This` to `Objects::Target(target)` (e.g., Equip).
pub(crate) const fn attaches_this_to(effect: &Effect, target: SpecIx) -> bool {
    matches!(
        *effect,
        Effect::Attach {
            objects: Objects::This,
            to,
        } | Effect::EquipPlaneswalker(to)
            if is_target_obj(to, target)
    )
}

/// Tone of an Aura or Equipment `face`'s static abilities affecting what it is attached to.
pub(crate) fn attached_face_tone(face: &Face) -> Option<TargetTone> {
    let mut acc = ToneAcc::None;
    for ability in face.abilities {
        if let Some(layer) = ability.layer()
            && matches!(layer.affected, Objects::AttachedTo)
        {
            acc = acc.merge(modifications_tone(layer.modifications));
        }
        if let Some(rule) = ability.rule() {
            acc = acc.merge(rule_change_tone(rule, None));
        }
        // "All damage that would be dealt to enchanted creature is dealt to its controller instead."
        if ability
            .replacement()
            .is_some_and(|replacement| replacement.rewrite == Rewrite::DealtToItsController)
        {
            acc = acc.merge(ToneAcc::One(TargetTone::Harmful));
        }
    }
    acc.finish()
}
