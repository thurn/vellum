//! What a filter, a choice of keywords and a permission to cast a spell may say of their subject.

use super::super::{Checked, Malformed};
use crate::continuous::{Governed, Modification};
use crate::effect::Players;
use crate::filter::Filter;
use crate::ids::Zone;

/// Whether `filter` is of permanents, "a creature an opponent controls would die": every part of it
/// must hold, one is that the object is on the battlefield, where it has a controller, and the
/// others ask what it is, whether you or an opponent controls it, and whether the ability's target
/// dealt it damage.
pub(in crate::check) const fn about_a_permanent(filter: &crate::Filter) -> bool {
    let Filter::All(each) = filter else {
        return false;
    };
    let mut on_battlefield = false;
    let mut i = 0;
    while i < each.len() {
        if matches!(each[i], Filter::InZone(Zone::Battlefield)) {
            on_battlefield = true;
        } else if !matches!(each[i], Filter::Whose(Players::EachOpponent))
            && !each[i].is_dealt_damage_by_target()
            && !about_the_object(&each[i], true)
        {
            return false;
        }
        i += 1;
    }
    on_battlefield
}

/// Whether `filter` asks only about what an object is, and whose it is where that is "yours":
/// owned by you, or for `permanents`, which have a controller, controlled by you.
pub(in crate::check) const fn about_the_object(filter: &crate::Filter, permanents: bool) -> bool {
    if permanents && matches!(filter, Filter::Whose(Players::You)) {
        return true;
    }
    if let Filter::Not(inner) = filter {
        return about_the_object(inner, permanents);
    }
    if let Filter::All(each) | Filter::AnyOf(each) = filter {
        let mut i = 0;
        while i < each.len() {
            if !about_the_object(&each[i], permanents) {
                return false;
            }
            i += 1;
        }
        return true;
    }
    matches!(
        filter,
        Filter::Any
            | Filter::Types(_)
            | Filter::Supertypes(_)
            | Filter::Historic
            | Filter::SubtypeWord(_)
            | Filter::ColorWords(_)
            | Filter::Colorless
            | Filter::Colored
            | Filter::ColorNotedInDraft(_)
            | Filter::CreatureTypeNotedInDraft(_)
            | Filter::CreatureTypeCountAtLeast(_)
            | Filter::Multicolored
            | Filter::ColorCount(_)
            | Filter::Token
            | Filter::NameFirstPrintedIn(_)
            | Filter::Named(_)
            | Filter::NameNotedInDraft(_)
            | Filter::Owned(Players::You)
    )
}

/// Whether each of `choices` gives one keyword or protection from one color and there are two or
/// more to choose among ([`Malformed::KeywordChoice`]).
pub(in crate::check) const fn one_keyword_each(
    choices: &[crate::Modification],
) -> Result<(), Malformed> {
    if choices.len() < 2 {
        return Err(Malformed::KeywordChoice);
    }
    let mut i = 0;
    while i < choices.len() {
        let one = matches!(
            choices[i],
            Modification::AddKeywords(set) if set.0.is_power_of_two()
        ) || matches!(
            choices[i],
            Modification::AddProtection(crate::Protection::ColorWords(colors)) if colors.is_one()
        );
        if !one {
            return Err(Malformed::KeywordChoice);
        }
        i += 1;
    }
    Ok(())
}

/// Whether what a permission to cast one spell says of it is something a spell can be changed to.
pub(super) const fn changes_spell(what: Governed) -> Checked {
    if let Governed::CastOnceFromGraveyard { changed, .. } = what
        && !adds_types(changed)
    {
        return Err(Malformed::NotYet(
            "a spell cast once from a graveyard changed by other than added card types and subtypes",
        ));
    }
    Ok(())
}

/// Whether each of `modifications` adds card types or a subtype: what a permission to cast a
/// spell may make of the spell, which has no other changes while it is on the stack.
const fn adds_types(modifications: &[Modification]) -> bool {
    let mut i = 0;
    while i < modifications.len() {
        if !matches!(
            modifications[i],
            Modification::AddTypes(_) | Modification::AddSubtypeWord(_)
        ) {
            return false;
        }
        i += 1;
    }
    true
}
