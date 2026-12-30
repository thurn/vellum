//! A spell's own reduction of its cost, which Oracle text prints in the paragraph of the cost it goes
//! with: "Flashback {8}{W}{W}. This spell costs {X} less to cast this way, where X is ..." and "This
//! spell costs {2} less to cast for each permanent sacrificed this way and {2} less to cast for each
//! other artifact or creature you've sacrificed this turn.".

use super::super::Ctx;
use super::super::filters::Kind;
use crate::ability::Ability;
use crate::continuous::{Governed, SpellCost};
use crate::cost::{CastingKind, CastingOption};
use crate::definition::Face;
use crate::effect::{Amount, Players};
use crate::{Span, Tally};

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

/// Whether `ability` takes as much off the spell's cost for each permanent its caster sacrificed
/// earlier in the turn as `option` does for each one sacrificed to cast it, of the same kind.
fn extends_its_sacrifice(option: CastingOption, ability: &Ability) -> bool {
    let CastingOption::ReducingSacrifice { filter, less } = option else {
        return false;
    };
    let Some(Governed::SpellCosts {
        change:
            SpellCost::LessBy(&Amount::Times(
                by,
                &Amount::Tally(Players::You, Tally::SacrificedMatching(earlier), Span::ThisTurn),
            )),
        ..
    }) = ability.rule().map(|rule| rule.what)
    else {
        return false;
    };
    ability.is_static_on_the_stack() && by == less && *earlier == filter
}

/// Whether the line of one of the face's costs says `ability` ([`with_its_reduction`],
/// [`with_earlier_sacrifices`]).
pub(super) fn said_with_its_cost(face: &Face, ability: &Ability) -> bool {
    let kind = reduced_kind(ability);
    (face.casting.iter()).any(|&option| {
        kind.is_some() && option.kind() == kind || extends_its_sacrifice(option, ability)
    })
}

/// `line`, the paragraph of `option`, with the clause of the ability that reduces the cost for each
/// "other" permanent sacrificed this turn.
pub(super) fn with_earlier_sacrifices(
    ctx: &mut Ctx,
    face: &Face,
    option: CastingOption,
    line: String,
) -> String {
    let CastingOption::ReducingSacrifice { filter, less } = option else {
        return line;
    };
    if !(face.abilities.iter()).any(|ability| extends_its_sacrifice(option, ability)) {
        return line;
    }
    let other = ctx.noun(filter, Kind::Permanent).singular(Kind::Permanent);
    let said = line.strip_suffix('.').unwrap_or(&line);
    format!(
        "{said} and {{{less}}} less to cast for each other {other} you've sacrificed this turn."
    )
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
