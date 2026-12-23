//! Changes to a static ability that leave every game the same, for which no mutant is made.

use vellum_card::{Filter, Modification, Objects, Types, Zone};

/// Whether `modification` takes away only keywords that another of `beside` says the same
/// objects can't have. "Lose hexproof and can't have or gain hexproof" is the same without its
/// first half: "can't have" takes the keyword away after every effect that gives it
/// ([CR 101.2]: "When a rule or effect allows or directs something to happen, and another
/// effect states that it can't happen, the “can't” effect takes precedence").
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
pub(super) fn loses_what_it_cant_have(modification: Modification, beside: &[Modification]) -> bool {
    let Modification::LoseKeywords(lost) = modification else {
        return false;
    };
    (beside.iter())
        .any(|m| matches!(m, Modification::CantHaveKeywords(barred) if barred.contains(lost)))
}

/// Whether `changed` differs from `affected` only in taking in permanents that are not
/// creatures, and every one of `modifications` changes only power and toughness. "Artifact
/// creatures you control get +2/+2" is the same as "artifacts you control get +2/+2":
/// [CR 208.3] says "A noncreature permanent has no power or toughness, even if it's a card with
/// a power and toughness printed on it".
///
/// [CR 208.3]: https://yawgatog.com/resources/magic-rules/#R2083
pub(super) fn only_adds_noncreatures(
    affected: Objects,
    changed: Objects,
    modifications: &[Modification],
) -> bool {
    let (
        Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(parts),
        },
        Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(changed),
        },
    ) = (affected, changed)
    else {
        return false;
    };
    let creature = Filter::Types(Types::CREATURE);
    let mut differing = parts.iter().zip(changed).filter(|(part, new)| part != new);
    parts.len() == changed.len()
        && modifications.iter().all(|m| {
            matches!(
                m,
                Modification::ModifyPt(..) | Modification::ModifyPtBy { .. }
            )
        })
        && differing
            .next()
            .is_some_and(|(part, new)| *part == creature && parts.contains(new))
        && differing.next().is_none()
}
