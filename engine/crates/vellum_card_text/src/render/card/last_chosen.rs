//! The name and creature type an Equipment last chose, said with what else it does to the creature.

use super::super::Ctx;
use super::super::abilities::sentences;
use super::super::words;
use crate::ability::Ability;
use crate::{ChosenKind, LayerSpec, Modification, Objects};

/// "Equipped creature has ward {1}, it can't be blocked, and its name and creature type are the
/// last chosen name and creature type.": a static ability whose last two parts give the chosen
/// values ([`Modification::Chosen`]), and in the same paragraph a rule about the same creature.
pub(super) fn identity(ctx: &mut Ctx, before: &Ability, ability: &Ability) -> Option<String> {
    let layer = before.layer()?;
    ability.rule()?;
    let (
        first @ [_, ..],
        [
            Modification::Chosen {
                kind: ChosenKind::CardName,
                set: true,
            },
            Modification::Chosen {
                kind: ChosenKind::CreatureType,
                set: true,
            },
        ],
    ) = layer.modifications.split_last_chunk::<2>()?
    else {
        return None;
    };
    if layer.affected != Objects::AttachedTo || layer.condition.is_some() {
        return None;
    }
    let host = ctx.attached_to();
    let gives = ctx.layered(&LayerSpec {
        modifications: first,
        ..*layer
    });
    let rule = words::uncapitalized(&ctx.paragraph(ability));
    let rule = rule.strip_prefix(&host)?.strip_suffix('.')?;
    Some(sentences(&[format!(
        "{gives}, it{rule}, and its name and creature type are the last chosen name and creature type"
    )]))
}
