//! Scores a declaration whose remaining attackers can be added independently.
//!
//! Implements: none. Supplies scores to the declare attackers search (see CR 508.1d).

use super::Chosen;

/// The most requirements a legal declaration of `chosen` and some of `optional`, each with the
/// requirements it would obey and whether it can't attack alone, obeys, no more than `limit`
/// attacking: `None` if there is none.
pub(super) fn best_of(limit: usize, chosen: Chosen, mut optional: Vec<(u32, bool)>) -> Option<u32> {
    if chosen.count > limit {
        return None;
    }
    let mut best: Option<u32> = None;
    let mut consider = |val: u32| {
        best = Some(best.map_or(val, |cur| cur.max(val)));
    };
    // k = 0 attackers.
    if chosen.count == 0 {
        consider(0);
    }
    // k = 1 attacker.
    if limit >= 1 {
        if chosen.count == 1 {
            if !chosen.sole_alone {
                consider(chosen.obeyed);
            }
        } else if chosen.count == 0
            && let Some(max_single) = optional
                .iter()
                .filter(|&&(_, alone)| !alone)
                .map(|&(req, _)| req)
                .max()
        {
            consider(max_single);
        }
    }
    // k >= 2 attackers: no creature attacks alone, so any subset up to `limit` is legal.
    if limit >= 2 && chosen.count + optional.len() >= 2 {
        let take = (limit - chosen.count).min(optional.len());
        vellum_kernel::sorting::by_key(&mut optional, |a| std::cmp::Reverse(a.0));
        let added: u32 = optional.iter().take(take).map(|&(r, _)| r).sum();
        consider(chosen.obeyed + added);
    }
    best
}
