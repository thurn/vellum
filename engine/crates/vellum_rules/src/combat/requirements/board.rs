//! The attackers that can still be declared, and the most requirements that a completion of the
//! declaration can obey (see [CR 508.1d](https://yawgatog.com/resources/magic-rules/#R5081d)): "If
//! the number of requirements that are being obeyed is fewer than the maximum possible number of
//! requirements that could be obeyed without disobeying any restrictions, the declaration of
//! attackers is illegal."
//!
//! Implements: none. Part of the declaration of attackers (CR 508.1).

use super::attack_scores::{Chosen, OptionalPick, best_of, needs_greater_power_to_attack};
use super::company::pays_for_the_rest;
use super::must_attack_count;
use super::solitary::company_to_attack;
use super::unless_also::Also;
use crate::bitboard::Bitboard;
use crate::combat::attack_cost::{AttackCosts, AttackSource};
use crate::combat::shared_attack::payer_of;
use crate::engine::interchangeable;
use crate::fixed::Full;
use crate::ids::SlotId;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;
use vellum_kernel::Number as _;

/// An eligible attacker and the rules that apply if it is selected.
#[derive(Clone, Copy)]
pub(super) struct AttackPick<S> {
    pub(super) slot: S,
    pub(super) required: u32,
    /// The fewest attackers that a declaration with it has ([`company_to_attack`]).
    pub(super) company: u16,
    pub(super) power: i64,
    pub(super) needs_greater: bool,
    pub(super) also: Also,
}

impl<S: SlotId> AttackPick<S> {
    /// The creature in `slot`, with the requirements it obeys by attacking if `required`.
    pub(super) fn of<L: Layout<Slot = S>>(
        s: &State<L>,
        t: &GameTable,
        slot: S,
        required: bool,
    ) -> Result<AttackPick<S>, Full> {
        let required = if required {
            must_attack_count(s, t, slot)?
        } else {
            0
        };
        let has_alone = !t.rules_of(RuleKind::Alone).is_empty();
        let company = company_to_attack(s, t, slot);
        let needs_greater = has_alone && needs_greater_power_to_attack(s, t, slot);
        let power = if has_alone {
            s.power(t, slot).to_i64()
        } else {
            0
        };
        Ok(AttackPick {
            slot,
            required,
            company,
            power,
            needs_greater,
            also: Also::of(s, t, slot, true),
        })
    }

    /// What [`best_of`] counts of it.
    pub(super) fn counted(self) -> OptionalPick {
        OptionalPick {
            required: self.required,
            company: self.company,
            power: self.power,
            needs_greater: self.needs_greater,
            also: self.also,
        }
    }
}

/// The parts of an attack declaration shared by every proposed pick of the same decision.
#[derive(Clone)]
pub(super) struct AttackBoard<S: SlotId> {
    pub(super) declared: Bitboard<S>,
    pub(super) chosen: Chosen,
    pub(super) limit: usize,
    /// How many of the eligible creatures can attack for free, if only so many can: no more of them
    /// are required to attack (see CR 508.1d).
    pub(super) free: Option<usize>,
    pub(super) paying: u64,
    pub(super) eligible: Vec<AttackPick<S>>,
}

impl<S: SlotId> AttackBoard<S> {
    /// Maximum requirements a legal completion with the optional extra attacker can obey.
    #[cold]
    #[inline(never)]
    pub(super) fn best<L: Layout<Slot = S>>(
        &self,
        s: &State<L>,
        t: &GameTable,
        extra: Option<AttackPick<S>>,
        costs: Option<&AttackCosts<L>>,
    ) -> Result<Option<u32>, Full> {
        let mut chosen = self.chosen;
        let mut attackers = self.declared;
        if let Some(pick) = extra {
            chosen = chosen.with(pick.counted());
            attackers.insert(pick.slot);
        }
        // Of a stack listed more than once, one token is the extra attacker.
        let skipped =
            extra.and_then(|extra| self.eligible.iter().position(|p| p.slot == extra.slot));
        let remaining = (self.eligible.iter().enumerate())
            .filter(|&(at, _)| Some(at) != skipped)
            .map(|(_, &pick)| pick);
        let best = match costs {
            None => {
                let optional: Vec<_> = match self.free {
                    None => remaining.map(AttackPick::counted).collect(),
                    Some(free) => (within(free, remaining.collect()).into_iter())
                        .map(AttackPick::counted)
                        .collect(),
                };
                best_of(self.limit, chosen, &optional)
            }
            Some(costs) => {
                let paying = self.paying + u64::from(extra.is_some() && costs.new_attackers_pay());
                let mut remaining: Vec<_> = remaining.collect();
                if let Some(free) = self.free {
                    remaining = within(free, remaining);
                }
                let remaining = remaining.into_iter();
                best_paid_attack(
                    s, t, costs, self.limit, chosen, attackers, paying, remaining,
                )?
            }
        };
        Ok(best)
    }
}

/// `picks` with only `free` of them, those that obey the most, required to attack: there are no
/// more places to attack for free.
fn within<S: SlotId>(free: usize, mut picks: Vec<AttackPick<S>>) -> Vec<AttackPick<S>> {
    vellum_kernel::sorting::by_key(&mut picks, |pick| std::cmp::Reverse(pick.required));
    for pick in picks.iter_mut().skip(free) {
        pick.required = 0;
    }
    picks
}

/// [`AttackBoard::best`] with a cost to attack in force: `chosen` and `attackers` are the creatures
/// declared with the candidate, of which `paying` attack at a cost.
///
/// With no free target to attack instead, every requirement is waived, so the question is
/// only whether a legal completion can be paid for. Adding an attacker never makes one cheaper,
/// so the declaration itself is the completion to test, or with the attackers that its creatures
/// can't attack without ([`pays_for_the_rest`]).
///
/// With a free target, creatures declared from now on attack it, but those that will tap take
/// their mana from what pays for the creatures already attacking at a cost.
/// The search counts such creatures by the mana they would take away. The rest are added
/// as freely as with no cost.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn best_paid_attack<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    costs: &AttackCosts<L>,
    limit: usize,
    chosen: Chosen,
    attackers: Bitboard<L::Slot>,
    paying: u64,
    eligible: impl Iterator<Item = AttackPick<L::Slot>>,
) -> Result<Option<u32>, Full> {
    if chosen.count > limit {
        return Ok(None);
    }
    if costs.new_attackers_pay() {
        if chosen.count == 0 {
            return Ok(Some(0));
        }
        let others: Vec<_> = eligible.collect();
        let complete = pays_for_the_rest(s, t, costs, limit, chosen, attackers, paying, &others)?;
        return Ok(complete.then_some(0));
    }
    if paying == 0 {
        let optional: Vec<_> = eligible.map(AttackPick::counted).collect();
        return Ok(best_of(limit, chosen, &optional));
    }
    if !costs.pays(s, t, paying, attackers)? {
        return Ok(None);
    }

    let mut classes: Vec<SourceClass<L::Slot>> = Vec::new();
    let mut free = Vec::new();
    let mut most_company = chosen.company;
    for pick in eligible {
        let (slot, needs) = (pick.slot, (pick.company, pick.needs_greater, pick.also));
        most_company = most_company.max(pick.company);
        let Some(source) = costs.tapped_source(s, t, slot) else {
            free.push(pick.counted());
            continue;
        };
        if let Some(class) = classes.iter_mut().find(|class| {
            class.source == source
                && class.needs == needs
                && payer_of(s, class.members[0].slot) == payer_of(s, slot)
                && (source != AttackSource::Rich || interchangeable(s, class.members[0].slot, slot))
        }) {
            class.members.push(pick);
        } else {
            classes.push(SourceClass {
                source,
                needs,
                members: vec![pick],
            });
        }
    }
    for class in &mut classes {
        // Given a count to exclude from the funds, take the attackers that obey the most
        // requirements.
        vellum_kernel::sorting::by_key(&mut class.members, |pick| std::cmp::Reverse(pick.required));
    }
    classes.sort_unstable_by_key(|class| std::cmp::Reverse(class.members[0].required));
    let search = PaidAttackSearch {
        limit,
        free: &free,
        most_company: usize::from(most_company),
        pays: |attackers| costs.pays(s, t, paying, attackers),
    };
    let mut best = None;
    search.visit(&classes, chosen, attackers, &mut best)?;
    Ok(best)
}

struct SourceClass<S> {
    source: AttackSource,
    /// The company each member needs, whether it needs greater power beside it, and the kinds of
    /// creature that it needs and is.
    needs: (u16, bool, Also),
    members: Vec<AttackPick<S>>,
}

struct PaidAttackSearch<'a, P> {
    limit: usize,
    free: &'a [OptionalPick],
    /// The most attackers that any creature needs a declaration with it to have.
    most_company: usize,
    pays: P,
}

impl<P> PaidAttackSearch<'_, P> {
    /// The declared attack is payable on entry. Stop a branch if its best completion with
    /// unlimited mana cannot improve the result. Stop taking members of a class when adding
    /// the next member makes payment impossible.
    fn visit<S: SlotId>(
        &self,
        classes: &[SourceClass<S>],
        chosen: Chosen,
        attackers: Bitboard<S>,
        best: &mut Option<u32>,
    ) -> Result<(), Full>
    where
        P: Fn(Bitboard<S>) -> Result<bool, Full>,
    {
        *best = (*best).max(best_of(self.limit, chosen, self.free));
        if classes.is_empty() || chosen.count == self.limit {
            return Ok(());
        }
        let mut all = self.free.to_vec();
        all.extend(
            classes
                .iter()
                .flat_map(|class| class.members.iter().map(|&pick| pick.counted())),
        );
        let upper = best_of(self.limit, chosen, &all);
        for (i, class) in classes.iter().enumerate() {
            let mut chosen = chosen;
            let mut attackers = attackers;
            for &pick in class.members.iter().take(self.limit - chosen.count) {
                // An optional attacker can only help if some attacker needs company, greater power
                // or a creature of its kind.
                if pick.required == 0
                    && !chosen.needs_greater_unmet()
                    && pick.also.useful(chosen.partners) == 0
                    && chosen.count + self.free.len() >= self.most_company
                {
                    break;
                }
                if *best >= upper {
                    return Ok(());
                }
                attackers.insert(pick.slot);
                if !(self.pays)(attackers)? {
                    break;
                }
                chosen = chosen.with(pick.counted());
                self.visit(&classes[i + 1..], chosen, attackers, best)?;
            }
        }
        Ok(())
    }
}
