//! Scores a declaration whose remaining attackers can be added independently.
//!
//! Implements: none. Supplies scores to the declare attackers search (see CR 508.1d).

use vellum_card::Governed;
use vellum_kernel::Number as _;

use crate::bitboard::Bitboard;
use crate::continuous::combat_rules::combat_rules_on;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;

/// The creatures a declaration of attackers already has, as the requirements solver counts them.
#[derive(Clone, Copy, Default)]
pub(super) struct Chosen {
    pub(super) count: usize,
    /// The fewest attackers that a declaration with these creatures has
    /// ([`super::company_to_attack`]).
    pub(super) company: u16,
    pub(super) obeyed: u32,
    pub(super) max_power: Option<i64>,
    pub(super) max_need: Option<i64>,
}

impl Chosen {
    /// The same with one more creature, which obeys `required` requirements by attacking.
    pub(super) fn with(
        self,
        required: u32,
        company: u16,
        power: i64,
        needs_greater: bool,
    ) -> Chosen {
        Chosen {
            count: self.count + 1,
            company: self.company.max(company),
            obeyed: self.obeyed + required,
            max_power: Some(self.max_power.map_or(power, |m| m.max(power))),
            max_need: if needs_greater {
                Some(self.max_need.map_or(power, |m| m.max(power)))
            } else {
                self.max_need
            },
        }
    }

    /// Whether some creature needs more attackers beside it than there are (see CR 508.1c).
    pub(super) fn short_of_company(self) -> bool {
        self.count < usize::from(self.company)
    }

    pub(super) fn needs_greater_unmet(self) -> bool {
        self.max_need
            .is_some_and(|n| self.max_power.is_none_or(|m| m <= n))
    }
}

/// Whether `slot` can't attack unless a creature with greater power also attacks (see CR 508.1c).
#[cold]
#[inline(never)]
pub(in crate::combat) fn needs_greater_power_to_attack<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> bool {
    let rules = combat_rules_on(s, t, slot).common(t.rules_of(RuleKind::Alone));
    rules.iter().any(|id| {
        matches!(
            t.rule(id).what,
            Governed::UnlessGreaterPower { attack: true, .. }
        )
    })
}

/// Whether `slot` can't block unless a creature with greater power also blocks (see CR 509.1b).
#[cold]
#[inline(never)]
pub(super) fn needs_greater_power_to_block<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> bool {
    let rules = combat_rules_on(s, t, slot).common(t.rules_of(RuleKind::Alone));
    rules.iter().any(|id| {
        matches!(
            t.rule(id).what,
            Governed::UnlessGreaterPower { block: true, .. }
        )
    })
}

/// Whether any declared attacker needs greater power and no declared attacker exceeds its power.
#[cold]
#[inline(never)]
pub(super) fn attack_greater_power_unmet<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    declared: Bitboard<L::Slot>,
) -> bool {
    let (mut max_power, mut max_need): (Option<i64>, Option<i64>) = (None, None);
    for &slot in s.battlefield() {
        if !declared.contains(slot) {
            continue;
        }
        let p = s.power(t, slot).to_i64();
        max_power = Some(max_power.map_or(p, |m| m.max(p)));
        if needs_greater_power_to_attack(s, t, slot) {
            max_need = Some(max_need.map_or(p, |m| m.max(p)));
        }
    }
    max_need.is_some_and(|n| max_power.is_none_or(|m| m <= n))
}

/// One optional attacker: `(required, company, power, needs_greater)`, where `company` is the fewest
/// attackers that a declaration with it has ([`super::company_to_attack`]).
pub(super) type OptionalPick = (u32, u16, i64, bool);

/// The most requirements a legal declaration of `chosen` and some of `optional` obeys, no more
/// than `limit` attacking: `None` if there is none.
pub(super) fn best_of(limit: usize, chosen: Chosen, optional: Vec<OptionalPick>) -> Option<u32> {
    if chosen.count > limit {
        return None;
    }
    if chosen.max_need.is_none() && !optional.iter().any(|&(_, _, _, ng)| ng) {
        let plain = optional.into_iter().map(|(r, a, _, _)| (r, a)).collect();
        return best_of_plain(limit, chosen, plain);
    }
    let mut best: Option<u32> = None;
    let mut consider = |val: Option<u32>| {
        if let Some(val) = val {
            best = Some(best.map_or(val, |cur| cur.max(val)));
        }
    };
    // Case 1: no creature needing greater power attacks (possible only if none is chosen yet).
    if chosen.max_need.is_none() {
        let plain: Vec<(u32, u16)> = optional
            .iter()
            .filter(|&&(_, _, _, ng)| !ng)
            .map(|&(r, a, _, _)| (r, a))
            .collect();
        consider(best_of_plain(limit, chosen, plain));
    }
    // Case 2: a creature already chosen has the greatest power (and doesn't need greater power).
    if let Some(m) = chosen.max_power
        && chosen.max_need.is_none_or(|n| m > n)
    {
        let kept: Vec<(u32, u16)> = optional
            .iter()
            .filter(|&&(_, _, p, ng)| !ng || p < m)
            .map(|&(r, a, _, _)| (r, a))
            .collect();
        consider(best_of_plain(limit, chosen, kept));
    }
    // Case 3: pick one optional creature without `needs_greater` as the greatest-power anchor.
    if chosen.count < limit {
        for (i, &(req, company, power, ng)) in optional.iter().enumerate() {
            if ng || chosen.max_need.is_some_and(|n| power <= n) {
                continue;
            }
            let with_anchor = chosen.with(req, company, power, false);
            let kept: Vec<(u32, u16)> = optional
                .iter()
                .enumerate()
                .filter(|&(j, &(_, _, p, ng_j))| j != i && (!ng_j || p < power))
                .map(|(_, &(r, a, _, _))| (r, a))
                .collect();
            consider(best_of_plain(limit, with_anchor, kept));
        }
    }
    best
}

/// [`best_of`] when no creature has a greater-power restriction. Each optional attacker is
/// `(required, company)`.
fn best_of_plain(limit: usize, chosen: Chosen, mut optional: Vec<(u32, u16)>) -> Option<u32> {
    let least = chosen.count.max(usize::from(chosen.company));
    let most = limit.min(chosen.count + optional.len());
    if chosen.count > limit || least > most {
        return None;
    }
    vellum_kernel::sorting::by_key(&mut optional, |a| std::cmp::Reverse(a.0));
    // With `count` attackers, those that need no more than that many may be among them, and the ones
    // that obey the most are. Once no creature needs more, a larger attack obeys no less.
    let needed = (optional.iter())
        .map(|&(_, company)| usize::from(company))
        .fold(least, usize::max);
    let mut best = None;
    for count in (least..needed.min(most)).chain([most]) {
        let take = count - chosen.count;
        let mut added = (optional.iter())
            .filter(|&&(_, company)| usize::from(company) <= count)
            .map(|&(required, _)| required);
        let mut taken = 0;
        let mut obeyed = chosen.obeyed;
        while taken < take
            && let Some(required) = added.next()
        {
            taken += 1;
            obeyed += required;
        }
        if taken == take {
            best = best.max(Some(obeyed));
        }
    }
    best
}
