//! A spell's own reduction of one kind of its costs, which Oracle text prints in the paragraph of
//! that cost: "Flashback {8}{W}{W}. This spell costs {X} less to cast this way, where X is ...".

use super::super::Ctx;
use crate::ability::Ability;
use crate::continuous::{Governed, SpellCost};
use crate::cost::{CastingKind, CastingOption};
use crate::definition::Face;

/// The kind of cost that `ability` reduces, if it is a spell's own reduction of one kind by an
/// amount ([`SpellCost::LessByForKind`]).
fn reduced_kind(ability: &Ability) -> Option<CastingKind> {
    let Governed::SpellCosts {
        change: SpellCost::LessByForKind(kind, _),
        ..
    } = ability.rule()?.what
    else {
        return None;
    };
    ability.is_static_on_the_stack().then_some(kind)
}

/// Whether the line of one of the face's costs says `ability` ([`with_its_reduction`]).
pub(super) fn said_with_its_cost(face: &Face, ability: &Ability) -> bool {
    reduced_kind(ability)
        .is_some_and(|kind| (face.casting.iter()).any(|option| option.kind() == Some(kind)))
}

/// `line`, the paragraph of `option`, with the sentence of the ability that reduces its cost before
/// the reminder text.
pub(super) fn with_its_reduction(
    ctx: &mut Ctx,
    face: &Face,
    option: CastingOption,
    line: String,
) -> String {
    let reduces = |ability: &&Ability| {
        let kind = reduced_kind(ability);
        kind.is_some() && kind == option.kind()
    };
    let Some(ability) = face.abilities.iter().find(reduces) else {
        return line;
    };
    let less = ctx.paragraph(ability);
    match line.split_once(" (") {
        Some((cost, reminder)) => format!("{cost}. {less} ({reminder}"),
        None => format!("{line}. {less}"),
    }
}
