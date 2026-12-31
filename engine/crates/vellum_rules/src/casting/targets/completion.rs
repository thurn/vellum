//! Whether the targets a spell still requires can be chosen so that its caster can pay for it,
//! where rules price the spell by what it targets ([`TargetPrices`]), and the same for an activated
//! ability ([`ActivationPrices`]).
//!
//! A spell with X targets on a full battlefield has more choices than can be tried one by one,
//! and an X that is too large has no choice to stop at. So the search tries one choice of those
//! that must cost alike and leave alike what later specs can choose: targets that every rule
//! answers for in the same way are one group ([`Group`]), a spec's targets are chosen as a set
//! and never in two orders, and a choice that no further target could make payable is left at
//! once. Where more targets may cost less, a spec that lets its number vary is tried with every
//! number of them.
//!
//! Implements: none. Searches the choices the parent module's rules allow.

use crate::card::{SpecIx, TargetSpec, Words};
use crate::continuous::ability_cost::ActivationPrices;
use crate::continuous::spell_cost::{Raise, TargetPrices};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{ObjectRef, State, Target};
use crate::table::GameTable;

use super::beside::{self, Key};
use super::{Itself, TargetSet, candidates_through};

/// One target spec that still needs `left` targets chosen and may have `more` besides, together
/// with the index where its ability or chosen mode begins so `distinct` excludes only earlier
/// targets of the same group.
#[derive(Clone, Copy)]
pub(super) struct Need {
    pub(super) ix: SpecIx,
    pub(super) spec: &'static TargetSpec,
    pub(super) group_start: usize,
    pub(super) left: u8,
    /// How many targets beyond those `left` may be chosen too. It is above zero only where more
    /// targets may cost less, since otherwise the fewest are the cheapest.
    pub(super) more: u8,
}

impl Need {
    /// The most targets that can still be chosen for it.
    fn most(&self) -> u64 {
        u64::from(self.left) + u64::from(self.more)
    }

    /// Whether what the spec at `at` chose can't be chosen for this one: the same spec, or an
    /// earlier one of the same ability or mode where this is "another target".
    fn avoids(&self, at: usize) -> bool {
        at == self.ix.index()
            || (self.spec.distinct && (self.group_start..self.ix.index()).contains(&at))
    }
}

/// What decides how a target changes the cost, and which specs it leaves a target fewer: the
/// answers the priced rules get for it, and whether each need could choose it.
#[derive(PartialEq, Eq)]
struct Class<L: Layout> {
    answers: Vec<u32>,
    fits: Vec<bool>,
    /// Whose it is, where a need restricts its targets by the others chosen.
    key: Option<Key<L>>,
}

/// A target some need can choose.
#[derive(Clone, Copy)]
struct Candidate<L: Layout> {
    target: Target<L>,
    class: usize,
    /// How many times it can be chosen: once, but for a stack of identical tokens in one slot.
    copies: u64,
}

/// The targets one need can still choose that are interchangeable: of one [`Class`], and
/// chosen for the same specs before.
struct Group<L: Layout> {
    class: usize,
    before: Vec<usize>,
    members: Vec<(Target<L>, u64)>,
    size: u64,
    /// What the spell costs more, at the least, with one of them chosen.
    raise: Raise,
}

impl<L: Layout> Group<L> {
    /// Adds `count` of the members to `chosen`.
    fn choose(&self, count: u64, chosen: &mut Vec<Target<L>>) {
        let mut left = count;
        for &(target, copies) in &self.members {
            for _ in 0..copies.min(left) {
                chosen.push(target);
                left -= 1;
            }
            if left == 0 {
                return;
            }
        }
    }
}

/// Who chooses the targets, what for, the announced X, the ability's source and the words the
/// specs are read through, as [`candidates_through`] takes them.
pub(super) type Chooser<L> = (Seat, Itself<L>, u64, Option<ObjectRef<L>>, Words);

/// What the targets of the spell or the activation change of its cost.
pub(super) enum Prices<'a, L: Layout> {
    Spell(TargetPrices<'a, L>),
    Activation(ActivationPrices<'a, L>),
}

impl<L: Layout> Prices<'_, L> {
    fn counts_targets(&self) -> bool {
        match self {
            Prices::Spell(prices) => prices.counts_targets(),
            Prices::Activation(prices) => prices.counts_targets(),
        }
    }

    fn raise(&self, targets: &[Target<L>]) -> Raise {
        match self {
            Prices::Spell(prices) => prices.raise(targets),
            Prices::Activation(prices) => prices.raise(targets),
        }
    }

    fn answers(&self, target: Target<L>) -> Vec<u32> {
        match self {
            Prices::Spell(prices) => prices.answers(target).into_iter().map(u32::from).collect(),
            Prices::Activation(prices) => prices.answers(target),
        }
    }
}

/// The search for a payable choice of every target the `needs` ask for.
pub(super) struct Completions<'a, 'p, L: Layout> {
    s: &'a State<L>,
    t: &'a GameTable,
    prices: Prices<'a, L>,
    needs: Vec<Need>,
    /// Whether a need restricts its targets by the others chosen ([`beside`]).
    restricted: bool,
    /// Whether one takes only permanents attached to another target.
    hosts: bool,
    /// Whether one takes only permanents that share a card type with another target, or have at
    /// most its mana value.
    compared: bool,
    sets: Vec<TargetSet<L>>,
    /// The members of each of `sets`.
    candidates: Vec<Vec<Candidate<L>>>,
    classes: Vec<Class<L>>,
    /// What each target of an activation takes off alone, the most first, with how many times it can
    /// be chosen ([`Completions::further`]).
    alone: Vec<(u32, u64)>,
    /// The raise of the last choice found payable.
    found: Raise,
    /// Whether the cost is payable with a raise, asked by the caller's own check.
    payable: &'p mut dyn FnMut(Raise) -> Result<bool, Full>,
    /// What `payable` said of each raise it was asked.
    asked: Vec<(Raise, bool)>,
    /// What [`Completions::after`] said of a target of a class, chosen for these specs before.
    tried: Vec<(usize, Vec<usize>, bool)>,
}

impl<'a, 'p, L: Layout> Completions<'a, 'p, L> {
    #[cold]
    #[inline(never)]
    pub(super) fn of(
        s: &'a State<L>,
        t: &'a GameTable,
        prices: Prices<'a, L>,
        mut needs: Vec<Need>,
        (you, itself, x, source, words): Chooser<L>,
        payable: &'p mut dyn FnMut(Raise) -> Result<bool, Full>,
    ) -> Self {
        let sets: Vec<_> = needs
            .iter()
            .map(|need| {
                let mut set = candidates_through(s, t, need.spec, you, itself, x, source, words);
                super::restricted::only_poisoned(s, need.spec, you, &mut set);
                set
            })
            .collect();
        for (need, &set) in needs.iter_mut().zip(&sets) {
            if need.more > 0 {
                let most = beside::most(s, t, need.spec, x, set);
                let more = most.saturating_sub(need.left.into());
                need.more = need.more.min(u8::try_from(more).unwrap_or(u8::MAX));
            }
        }
        let restricted = needs.iter().any(|need| beside::restricts(need.spec));
        // Neither what is attached to what nor what blocked what is told by a class.
        let hosts = (needs.iter()).any(|need| {
            need.spec.attached_to_target.is_some()
                || need.spec.blocked_this_turn_by_target.is_some()
        });
        let compared = needs.iter().any(|need| {
            need.spec.shares_card_type_with.is_some() || need.spec.at_most_target.is_some()
        });
        let mut search = Self {
            s,
            t,
            prices,
            restricted,
            hosts,
            compared,
            needs,
            sets,
            candidates: Vec::new(),
            classes: Vec::new(),
            alone: Vec::new(),
            found: Raise::NONE,
            payable,
            asked: Vec::new(),
            tried: Vec::new(),
        };
        for at in 0..search.needs.len() {
            let candidates = search.sets[at]
                .targets(s, search.needs[at].ix)
                .into_iter()
                .map(|target| Candidate {
                    target,
                    class: search.class_of(target),
                    copies: target
                        .as_object()
                        .map_or(1, |object| s.multiplicity(object.slot)),
                })
                .collect();
            search.candidates.push(candidates);
        }
        search.find_alone();
        search
    }

    /// Finds what each candidate takes off an activation alone.
    fn find_alone(&mut self) {
        let Prices::Activation(prices) = &self.prices else {
            return;
        };
        let mut of_class: Vec<Option<u32>> = vec![None; self.classes.len()];
        for candidate in self.candidates.iter().flatten() {
            let less =
                *of_class[candidate.class].get_or_insert_with(|| prices.alone(candidate.target));
            if less > 0 {
                self.alone.push((less, candidate.copies));
            }
        }
        vellum_kernel::sorting::by_key(&mut self.alone, |&(less, _)| std::cmp::Reverse(less));
    }

    /// The most that `more` further targets take off an activation. Together, no targets take off
    /// more than the sum of what each does alone.
    fn further(&self, more: u32) -> u32 {
        let mut left = u64::from(more);
        let mut sum = 0u32;
        for &(less, copies) in &self.alone {
            if left == 0 {
                break;
            }
            let taken = copies.min(left);
            left -= taken;
            sum = sum.saturating_add(less.saturating_mul(u32::try_from(taken).unwrap_or(u32::MAX)));
        }
        sum
    }

    /// The least that any choice of every target can raise the cost by.
    pub(super) fn bound(&self) -> Raise {
        (self.needs.first()).map_or(self.prices.raise(&[]), |need| {
            self.least(0, need.most(), &[])
        })
    }

    /// The raise of a choice that is payable with nothing chosen yet, by an answer of `payable` that
    /// may have changed since it was last asked.
    pub(super) fn cheap(&mut self) -> Result<Option<Raise>, Full> {
        self.asked.clear();
        Ok(self.any()?.then_some(self.found))
    }

    /// Whether some choice is payable with nothing chosen yet.
    pub(super) fn any(&mut self) -> Result<bool, Full> {
        self.from(&mut Vec::new())
    }

    /// Whether some choice is payable after `chosen`.
    pub(super) fn from(&mut self, chosen: &mut Vec<Target<L>>) -> Result<bool, Full> {
        self.fill(0, chosen)
    }

    /// Whether some choice is payable once `target` is chosen after `chosen`.
    pub(super) fn after(
        &mut self,
        target: Target<L>,
        chosen: &mut Vec<Target<L>>,
    ) -> Result<bool, Full> {
        let class = self.class_of(target);
        let before = chosen_for(target, chosen);
        if let Some((.., found)) = self
            .tried
            .iter()
            .find(|(of, specs, _)| *of == class && *specs == before)
        {
            return Ok(*found);
        }
        chosen.push(target);
        let found = self.fill(0, chosen)?;
        chosen.pop();
        self.tried.push((class, before, found));
        Ok(found)
    }

    /// The index in `classes` of `target`'s.
    fn class_of(&mut self, target: Target<L>) -> usize {
        let class = Class {
            answers: self.prices.answers(target),
            fits: self.sets.iter().map(|set| set.holds(target)).collect(),
            key: self.restricted.then(|| {
                let compared = self.compared.then_some(self.t);
                Key::of(self.s, target, self.hosts, compared)
            }),
        };
        self.classes
            .iter()
            .position(|known| *known == class)
            .unwrap_or_else(|| {
                self.classes.push(class);
                self.classes.len() - 1
            })
    }

    fn pays(&mut self, raise: Raise) -> Result<bool, Full> {
        if let Some(&(_, pays)) = self.asked.iter().find(|(asked, _)| *asked == raise) {
            return Ok(pays);
        }
        let pays = (self.payable)(raise)?;
        self.asked.push((raise, pays));
        Ok(pays)
    }

    /// The least the spell can cost more once `more` further targets of the need at `at`, and
    /// those of the needs after it, may follow `chosen`.
    fn least(&self, at: usize, more: u64, chosen: &[Target<L>]) -> Raise {
        let later = self.needs[at + 1..].iter().map(Need::most).sum::<u64>();
        let more = u32::try_from(more.saturating_add(later)).unwrap_or(u32::MAX);
        match &self.prices {
            Prices::Spell(prices) => prices.least(chosen, more),
            Prices::Activation(prices) => prices.least(chosen, self.further(more)),
        }
    }

    /// Whether the need at `at` can have `target` beside those of `chosen` that restrict it.
    fn stands_beside(&self, at: usize, target: Target<L>, chosen: &[Target<L>]) -> bool {
        let need = &self.needs[at];
        !self.restricted
            || beside::stands(
                self.s,
                self.t,
                need.spec,
                (need.ix, need.group_start),
                target,
                chosen,
            )
    }

    /// Whether the needs from the one at `at` can be filled after `chosen`.
    fn fill(&mut self, at: usize, chosen: &mut Vec<Target<L>>) -> Result<bool, Full> {
        let Some(&need) = self.needs.get(at) else {
            self.found = self.prices.raise(chosen);
            return self.pays(self.found);
        };
        if !self.pays(self.least(at, need.most(), chosen))? {
            return Ok(false);
        }
        let mut groups = self.groups(at, chosen);
        // The cheapest first, so that a payable choice is found soon.
        vellum_kernel::sorting::by_key(&mut groups, |group| group.raise);
        self.choose(at, &groups, (need.left.into(), need.more.into()), 0, chosen)
    }

    /// The targets the need at `at` can choose after `chosen`.
    fn groups(&self, at: usize, chosen: &mut Vec<Target<L>>) -> Vec<Group<L>> {
        let need = self.needs[at];
        let mut groups: Vec<Group<L>> = Vec::new();
        for &Candidate {
            target,
            class,
            copies,
        } in &self.candidates[at]
        {
            let before = chosen_for(target, chosen);
            let taken = before.iter().filter(|&&spec| need.avoids(spec)).count();
            let copies = copies.saturating_sub(u64::try_from(taken).unwrap_or(u64::MAX));
            if copies == 0 || !self.stands_beside(at, target, chosen) {
                continue;
            }
            let known = groups
                .iter_mut()
                .find(|group| group.class == class && group.before == before);
            if let Some(group) = known {
                group.members.push((target, copies));
                group.size = group.size.saturating_add(copies);
                continue;
            }
            chosen.push(target);
            let raise = self.least(at, 0, chosen);
            chosen.pop();
            groups.push(Group {
                class,
                before,
                members: vec![(target, copies)],
                size: copies,
                raise,
            });
        }
        if beside::one_each(need.spec) {
            for group in &mut groups {
                group.size = group.size.min(1);
            }
        }
        groups
    }

    /// Whether the need at `at` can choose `left` more targets from `groups`, and up to `more`
    /// beyond them, and the needs after it theirs. How many of a group are chosen matters only to a later need that must
    /// avoid them. Where there is none, one is chosen of each group used, and `spare` counts the
    /// others of those groups, which fill the rest.
    fn choose(
        &mut self,
        at: usize,
        groups: &[Group<L>],
        (left, more): (u64, u64),
        spare: u64,
        chosen: &mut Vec<Target<L>>,
    ) -> Result<bool, Full> {
        if left <= spare && self.fill(at + 1, chosen)? {
            return Ok(true);
        }
        let spec = self.needs[at].ix.index();
        // A cost for each target depends on every one chosen too.
        let counted = self.needs[at].more > 0
            || self.prices.counts_targets()
            || self.needs[at + 1..].iter().any(|need| need.avoids(spec));
        for (i, group) in groups.iter().enumerate() {
            let sizes = groups[i..].iter().map(|group| group.size);
            if left + more == 0 || sizes.fold(spare, u64::saturating_add) < left {
                return Ok(false);
            }
            // One of the same need may have come from a group before this.
            if !self.stands_beside(at, group.members[0].0, chosen) {
                continue;
            }
            let most = group.size.min(left + more);
            for count in (1..=if counted { most } else { 1 }).rev() {
                let before = chosen.len();
                // A second target of the group tells "targets only" that there are several.
                group.choose(if counted { count } else { most.min(2) }, chosen);
                let spare = if counted {
                    0
                } else {
                    spare.saturating_add(group.size - 1)
                };
                let after = (
                    left.saturating_sub(count),
                    more - count.saturating_sub(left),
                );
                let found = self.pays(self.least(at, after.0 + after.1, chosen))?
                    && self.choose(at, &groups[i + 1..], after, spare, chosen)?;
                chosen.truncate(before);
                if found {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
}

/// The specs among those of `chosen` that chose what `target` is.
fn chosen_for<L: Layout>(target: Target<L>, chosen: &[Target<L>]) -> Vec<usize> {
    chosen
        .iter()
        .filter(|other| other.same_choice(target))
        .map(|other| other.spec().index())
        .collect()
}

impl<L: Layout> TargetSet<L> {
    /// Each member as a target for `spec`: the objects by slot, then the players, then the
    /// abilities.
    pub(super) fn targets(&self, s: &State<L>, spec: SpecIx) -> Vec<Target<L>> {
        let objects = self.objects.one_per_stack().sorted(|slot| slot).into_iter();
        objects
            .map(|slot| Target::object(spec, s.object_ref(slot)))
            .chain((self.players.in_seat_order()).map(|player| Target::player(spec, player)))
            .chain(
                (0..64)
                    .filter(|place| self.abilities & (1 << place) != 0)
                    .map(|place| Target::ability(spec, place)),
            )
            .collect()
    }

    fn holds(&self, target: Target<L>) -> bool {
        let mut without = *self;
        without.remove(target);
        without != *self
    }
}

#[cfg(test)]
mod tests;
