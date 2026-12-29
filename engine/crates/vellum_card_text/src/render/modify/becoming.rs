//! Which parts of an effect are said in one "becomes ..." clause.

use super::each::becomes_a_frog;
use crate::continuous::Modification;

/// Whether every part gives a keyword or an ability, which several targets "gain" with no
/// "each": "X target creatures gain islandwalk".
pub(super) fn grants_only(modifications: &[Modification]) -> bool {
    (modifications.iter())
        .all(|m| matches!(m, Modification::AddKeywords(_) | Modification::Grant(_)))
}

/// Whether the effect sets the card types and something more that a card says in the same
/// words, "becomes a green Elk creature with base power and toughness 3/3".
pub(super) fn becomes_one_thing(modifications: &[Modification]) -> bool {
    (modifications
        .iter()
        .any(|m| matches!(m, Modification::SetTypes(_)))
        || becomes_a_subtype(modifications)
        || becomes_a_frog(modifications))
        && modifications
            .iter()
            .filter(|&&m| part_of_becoming(m))
            .count()
            > 1
}

/// Whether an effect changes a creature's type and its base power and toughness and leaves its
/// card types alone: "becomes a Citizen with base power and toughness 1/1", or with new colors
/// "becomes a green and blue Fractal with base power and toughness each equal to X plus 1".
pub(super) fn becomes_a_subtype(modifications: &[Modification]) -> bool {
    let any = |part: fn(&Modification) -> bool| modifications.iter().any(part);
    any(|m| matches!(m, Modification::SetSubtypeWord(_)))
        && any(|m| matches!(m, Modification::SetBasePt(..)))
        && !any(|m| {
            !matches!(
                m,
                Modification::SetSubtypeWord(_)
                    | Modification::SetColorWords(_)
                    | Modification::SetBasePt(..)
                    | Modification::AddKeywords(_)
            )
        })
}

/// Whether a part is said in "becomes a [colors] [subtype] [types] with base power and
/// toughness [P/T]".
pub(super) fn part_of_becoming(modification: Modification) -> bool {
    matches!(
        modification,
        Modification::SetTypes(_)
            | Modification::SetColorWords(_)
            | Modification::SetSubtypeWord(_)
            | Modification::SetBasePt(..)
    )
}
