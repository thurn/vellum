//! How a change of damage that ends with the turn says so.

use super::{Ctx, Dealt, damage_kind};
use crate::continuous::{DamageMatch, Duration, Rewrite};
use crate::effect::{Objects, Players, Recipients};
use crate::filter::Filter;

/// `clause` with "this turn" beside what would be dealt: "if a source you control would deal
/// noncombat damage to a permanent or player this turn, it deals that much damage plus X instead".
/// A fixed addition or amount names the recipient again: "that much damage plus 2 to that permanent or
/// player instead".
pub(super) fn said(clause: &str, rewrite: Rewrite) -> String {
    let clause = clause.replacen(", it deals", " this turn, it deals", 1);
    if matches!(rewrite, Rewrite::Plus(_) | Rewrite::SetDamage(_)) {
        return clause;
    }
    clause.replacen(" to that permanent or player instead", " instead", 1)
}

/// Formats `Prevention::All` with `PreventSide::By` and no chosen source. When `after` is set
/// the duration precedes the source; otherwise noncombat prevention places the subject before
/// "would deal this turn" (e.g. "prevent all damage target instant or sorcery spell would deal
/// this turn").
fn all_by(after: bool, damage: &str, subject: &str) -> Option<String> {
    if after {
        Some(format!(
            "prevent all {damage} that would be dealt this turn by {subject}"
        ))
    } else {
        // "Prevent all combat damage X target creatures would deal this turn."
        (damage == "damage" || subject.starts_with("X target "))
            .then(|| format!("prevent all {damage} {subject} would deal this turn"))
    }
}

/// "Prevent all combat damage that would be dealt this turn by target attacking creature" and
/// "by creatures target opponent controls": how long comes before what deals it. "By creatures
/// your opponents control" has no "all" before them.
pub(super) fn duration_before_dealer(
    to: Recipients,
    subject: &str,
    damage: &str,
) -> Option<String> {
    let opponents = matches!(
        to,
        Recipients::Permanents(Objects::All {
            filter: Filter::All(parts),
            ..
        }) if parts.contains(&Filter::Whose(&Players::EachOpponent))
    );
    // "By non-Elf creatures": how long comes before a kind that leaves one subtype out.
    let but_one_subtype = matches!(
        to,
        Recipients::Permanents(Objects::All {
            filter: Filter::All(parts),
            ..
        }) if parts.iter().any(|part| matches!(part, Filter::Not(Filter::SubtypeWord(_))))
    );
    let after = but_one_subtype
        || subject.starts_with("target ") && subject.contains(" with ")
        || matches!(to, Recipients::Permanents(Objects::InZoneOf { .. }))
        || opponents;
    let subject = subject.strip_prefix("all ").unwrap_or(subject);
    all_by(after, damage, subject)
}

/// "Each time target permanent would deal damage to a permanent or player this turn, it deals double
/// that damage to that permanent or player instead": a change until end of turn of what one target
/// deals. None for any other change of damage.
pub(super) fn each_time(
    ctx: &mut Ctx,
    matching: &DamageMatch,
    dealt: Dealt,
    duration: Duration,
) -> Option<String> {
    let (Filter::OneOf(dealer @ Objects::Target(_)), None, Dealt::Times(2), Duration::EndOfTurn) =
        (matching.source, matching.to, dealt, duration)
    else {
        return None;
    };
    let dealer = ctx.objects(*dealer);
    let damage = damage_kind(matching.combat);
    Some(format!(
        "each time {dealer} would deal {damage} to a permanent or player this turn, it deals double \
         that damage to that permanent or player instead"
    ))
}
