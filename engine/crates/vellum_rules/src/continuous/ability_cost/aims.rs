//! What the targets of one activation change of its cost, asked for the many choices of targets
//! that a question tries, as [`super::super::spell_cost::TargetPrices`] says it for a spell.
//!
//! Implements: none. Reads the changes the parent module finds.

use vellum_card::{Amount, Filter};

use crate::card::Ability;
use crate::continuous::rule_change::object_rules;
use crate::continuous::spell_cost::Raise;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, State, Target};
use crate::table::GameTable;

use super::{accepts_target, aimed_increase, aimed_reduction, aims_at, any_aimed, counted};

/// One rule that changes what activations cost by what they target.
struct AimedRule<L: Layout> {
    /// The permanent that makes it, and that permanent's controller.
    maker: (L::Slot, Seat),
    /// The targets it is for.
    filter: &'static Filter,
    /// How much it takes off, where that is a number of the target.
    amount: Option<&'static Amount>,
}

/// The changes that the targets chosen for one activation of `ability`, of the object in `source`,
/// make to its cost: those of its own words and those of the permanents whose static abilities
/// read the targets ([`vellum_card::AbilityCost::targeting`]).
#[derive(Clone, Copy)]
pub(crate) struct ActivationPrices<'a, L: Layout> {
    s: &'a State<L>,
    t: &'a GameTable,
    player: Seat,
    source: L::Slot,
    ability: &'a Ability,
    /// Whether how many targets of a kind there are may matter, not only whether there is one.
    counted: bool,
}

impl<'a, L: Layout> ActivationPrices<'a, L> {
    /// None where no target changes the cost as the game stands.
    #[cold]
    #[inline(never)]
    pub(crate) fn of(
        s: &'a State<L>,
        t: &'a GameTable,
        player: Seat,
        source: L::Slot,
        ability: &'a Ability,
    ) -> Option<Self> {
        let mut prices = Self {
            s,
            t,
            player,
            source,
            ability,
            counted: false,
        };
        let own = ability.aimed_cost_reduction().is_some()
            || ability.target_reduction().is_some()
            || ability.cost().reads_target();
        let rules = prices.any_rule(&mut |_| true);
        prices.counted = ability.aimed_cost_reduction().is_some()
            || ability.reduces_for_all_targets()
            || rules && prices.any_rule(&mut |rule| rule.amount.is_some());
        (own || rules).then_some(prices)
    }

    /// Whether `found` says so of a rule that reads the targets. One that is not for this activation
    /// is among them.
    fn any_rule(&self, found: &mut dyn FnMut(AimedRule<L>) -> bool) -> bool {
        let (s, t) = (self.s, self.t);
        if self.ability.is_special_action() || !any_aimed(t) {
            return false;
        }
        let rules = t.rules_of(RuleKind::AbilityCost);
        for (maker, d) in s.permanents_with_derived() {
            for id in object_rules(s, t, maker).common(rules).iter() {
                if let Some((cost, amount)) = t.rule(id).what.ability_cost()
                    && let Some(filter) = cost.targeting
                    && found(AimedRule {
                        maker: (maker, d.controller),
                        filter,
                        amount,
                    })
                {
                    return true;
                }
            }
        }
        false
    }

    /// Whether how many targets of a kind there are may matter, not only whether there is one.
    pub(crate) fn counts_targets(&self) -> bool {
        self.counted
    }

    /// What the total cost is raised by with the targets `targets` alone, as the parent module
    /// counts it once they are chosen.
    pub(crate) fn raise(&self, targets: &[Target<L>]) -> Raise {
        self.lowered_further(targets, 0)
    }

    /// [`ActivationPrices::raise`] at the least, once further targets are chosen whose reductions
    /// come to `further` were each the only target.
    pub(crate) fn least(&self, targets: &[Target<L>], further: u32) -> Raise {
        // Until every target is chosen, whether all are of a kind is open.
        let all = if self.ability.reduces_for_all_targets() {
            (self.ability.target_reduction()).map_or(0, |(generic, _)| u32::from(generic))
        } else {
            0
        };
        self.lowered_further(targets, further.saturating_add(all))
    }

    fn lowered_further(&self, targets: &[Target<L>], further: u32) -> Raise {
        let (s, t) = (self.s, self.t);
        let targets: Vec<L::Slot> = (targets.iter())
            .filter_map(|target| target.as_object())
            .map(|target| target.slot)
            .collect();
        let of = (self.player, self.source, self.ability);
        let more = aimed_increase(s, t, of.0, of.1, of.2, &targets);
        let less = aimed_reduction(s, t, of.0, of.1, of.2, &targets).saturating_add(further);
        Raise {
            mana: i64::from(more) - i64::from(less),
            life: 0,
            added: more,
        }
    }

    /// The generic mana taken off with `target` as the only target.
    pub(crate) fn alone(&self, target: Target<L>) -> u32 {
        let Some(target) = target.as_object() else {
            return 0;
        };
        aimed_reduction(
            self.s,
            self.t,
            self.player,
            self.source,
            self.ability,
            &[target.slot],
        )
    }

    /// What `target` is to each change, in a fixed order. Two targets with the same answers change
    /// the cost alike. A player or an ability changes nothing.
    pub(crate) fn answers(&self, target: Target<L>) -> Vec<u32> {
        let Some(target) = target.as_object() else {
            return Vec::new();
        };
        let (s, t, target) = (self.s, self.t, target.slot);
        let own = |amount| {
            crate::interpret::amount_aimed(s, t, self.source, self.player, amount, target)
                .unwrap_or(u32::MAX)
        };
        let mut answers = Vec::new();
        answers.extend(
            self.ability
                .aimed_cost_reduction()
                .map(|amount| own(*amount)),
        );
        answers.extend(
            (self.ability.target_reduction())
                .map(|(_, filter)| u32::from(accepts_target(s, t, self.player, filter, target))),
        );
        if self.ability.cost().reads_target() {
            answers.extend((self.ability.cost().aimed_amounts()).map(|amount| own(*amount)));
        }
        self.any_rule(&mut |rule| {
            let named = aims_at(s, t, rule.maker, rule.filter, target);
            answers.push(u32::from(named));
            if let Some(amount) = rule.amount {
                let less = if named {
                    counted(s, t, rule.maker, *amount, Some(target))
                } else {
                    0
                };
                answers.push(less);
            }
            false
        });
        answers
    }
}
