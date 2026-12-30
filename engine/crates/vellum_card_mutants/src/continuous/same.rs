//! Changes to a continuous effect that leave every game the same, for which no mutant is made.

use vellum_card::{
    Filter, Governed, Keywords, Modification, Objects, Players, RuleChange, Types, When, Zone,
};

/// Whether `modification` takes away only keywords that another of `beside` says the same
/// objects can't have. "Lose hexproof and can't have or gain hexproof" is the same without its
/// first half: "can't have" takes the keyword away after every effect that gives it
/// ([CR 101.2]: "When a rule or effect allows or directs something to happen, and another
/// effect states that it can't happen, the “can't” effect takes precedence").
///
/// Nor does "loses banding and all 'bands with other' abilities" change without its second half
/// ([CR 702.22b]: "If an effect causes a permanent to lose banding, the permanent loses all “bands
/// with other” abilities as well").
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
/// [CR 702.22b]: https://yawgatog.com/resources/magic-rules/#R70222b
pub(super) fn loses_what_it_cant_have(modification: Modification, beside: &[Modification]) -> bool {
    if modification == Modification::LoseBandsWithOther {
        return (beside.iter()).any(
            |m| matches!(m, Modification::LoseKeywords(lost) if lost.contains(Keywords::BANDING)),
        );
    }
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

/// A static ban or one lasting until end of turn written for "you" stops every creature
/// matching its filter. Written for each player, it stops each player's matching creatures.
/// These are the same attackers if the filter is independent of who "you" are ([CR 508.1c]):
/// "The active player checks each creature they control to see whether it's affected by any
/// restrictions". A ban on opponents alone still lets the caster's creatures attack.
///
/// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
pub(crate) fn bans_the_same_attackers(rule: &RuleChange, players: Players) -> bool {
    let Governed::Attack(Objects::All {
        zone: Zone::Battlefield,
        filter,
    }) = rule.what
    else {
        return false;
    };
    rule.when == When::Never
        && rule.players == Players::You
        && players == Players::EachPlayer
        && reads_no_player(&filter)
}

/// Whether `filter` asks only about the creature itself. A filter this doesn't know may ask who
/// "you" are, so its mutant stays.
fn reads_no_player(filter: &Filter) -> bool {
    match filter {
        Filter::Any | Filter::Types(_) | Filter::Keywords(_) => true,
        Filter::Not(inner) => reads_no_player(inner),
        Filter::All(parts) => parts.iter().all(reads_no_player),
        _ => false,
    }
}
