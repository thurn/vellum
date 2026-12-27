//! How a change of damage that ends with the turn says so.

use crate::continuous::Rewrite;

/// `clause` with "this turn" beside what would be dealt: "if a source you control would deal
/// noncombat damage to a permanent or player this turn, it deals that much damage plus X instead".
/// A fixed addition names the recipient again: "that much damage plus 2 to that permanent or
/// player instead".
pub(super) fn said(clause: &str, rewrite: Rewrite) -> String {
    let clause = clause.replacen(", it deals", " this turn, it deals", 1);
    if matches!(rewrite, Rewrite::Plus(_)) {
        return clause;
    }
    clause.replacen(" to that permanent or player instead", " instead", 1)
}

/// Formats `Prevention::All` with `PreventSide::By` and no chosen source. When `after` is set
/// the duration precedes the source; otherwise noncombat prevention places the subject before
/// "would deal this turn" (e.g. "prevent all damage target instant or sorcery spell would deal
/// this turn").
pub(super) fn all_by(after: bool, damage: &str, subject: &str) -> Option<String> {
    if after {
        Some(format!(
            "prevent all {damage} that would be dealt this turn by {subject}"
        ))
    } else {
        (damage == "damage").then(|| format!("prevent all {damage} {subject} would deal this turn"))
    }
}
