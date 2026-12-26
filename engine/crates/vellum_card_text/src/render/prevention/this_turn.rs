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
