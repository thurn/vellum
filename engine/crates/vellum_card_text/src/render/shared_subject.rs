//! Two instructions about one subject that one sentence says, the subject once.

use crate::effect::{Amount, Effect, Objects, Players};
use crate::{Duration, Modification, Recipients};

/// Adds the first of `more`, said of `effect`, to the last of `clauses` with "and" where the
/// two share their subject.
pub(super) fn join_shared_subject(
    clauses: &mut [String],
    previous: Option<&Effect>,
    effect: &Effect,
    more: &mut Vec<String>,
) {
    if let Some(last) = clauses.last_mut()
        && let Some(added) = previous
            .zip(more.first())
            .and_then(|(before, next)| shared_subject(before, effect, next))
    {
        last.push_str(" and ");
        last.push_str(added);
        more.remove(0);
    }
}

/// Whether two instructions deal damage to two different targets, which one sentence says:
/// "This spell deals 2 damage to any target and 1 damage to any other target."
fn damage_to_two_targets(before: &Effect, after: &Effect) -> bool {
    matches!(
        (before, after),
        (
            Effect::DealDamage {
                to: Recipients::Permanents(Objects::Target(first))
                    | Recipients::Players(Players::Target(first))
                    | Recipients::Both(Players::Target(first), _),
                amount: Amount::Fixed(_),
            },
            Effect::DealDamage {
                to: Recipients::Permanents(Objects::Target(second))
                    | Recipients::Players(Players::Target(second))
                    | Recipients::Both(Players::Target(second), _),
                amount: Amount::Fixed(_),
            }
        ) if first != second
    )
}

/// What `clause`, said of `after`, adds with "and" to the sentence before it about the same
/// subject: "... and 1 damage to any other target", "this creature gets +1/+0 until end of
/// turn and can't be blocked this turn".
fn shared_subject<'a>(before: &Effect, after: &Effect, clause: &'a str) -> Option<&'a str> {
    if damage_to_two_targets(before, after) {
        return clause.split_once(" deals ").map(|(_, rest)| rest);
    }
    if !matches!(
        (before, after),
        (
            Effect::Modify {
                modifications: [
                    Modification::ModifyPt(..) | Modification::AddKeywords(..),
                    ..
                ],
                duration: Duration::EndOfTurn,
                ..
            },
            Effect::ChangeRule { .. },
        )
    ) {
        return None;
    }
    clause
        .find("can't be blocked this turn")
        .map(|at| &clause[at..])
}

/// "Put a muster counter on this enchantment. Then create a token for each muster counter on
/// it."
pub(super) fn counts_the_counter_just_put(before: &Effect, after: &Effect) -> bool {
    matches!(
        (before, after),
        (
            Effect::AddCounters {
                objects: Objects::This,
                kind: put,
                ..
            },
            Effect::CreateTokens {
                count: Amount::Counters(Objects::This, counted),
                ..
            }
        ) if put == counted
    )
}
