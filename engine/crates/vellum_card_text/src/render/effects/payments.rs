//! The payments an effect offers as it resolves: "you may pay [cost]", "any amount of {E}" and
//! "any amount of life".

use super::Ctx;
use crate::render::words::capitalized;
use crate::{Amount, Comparison, Condition, CounterKind, Effect, Players};

impl Ctx {
    /// "You may pay any amount of {E}", or "any number of [kind] counters".
    pub(super) fn pay_any_counters(&mut self, player: Players, kind: CounterKind) -> Vec<String> {
        self.may = true;
        let (paid, counted) = if kind == CounterKind::Energy {
            (
                "any amount of {E}".to_owned(),
                "the amount of {E}".to_owned(),
            )
        } else {
            let name = kind.name();
            (
                format!("any number of {name} counters"),
                format!("the number of {name} counters"),
            )
        };
        self.paid_this_way = Some(format!("{counted} paid this way"));
        vec![self.clause(player, ("pay", "pays"), |_| paid)]
    }

    /// "You may pay one or more {E}. If you do, ..." or "When you do, ...": a payment of any
    /// number of counters is said so when the next instruction happens only if the player paid
    /// some ([`crate::effect::build::may_pay_positive_counters`]).
    pub(in crate::render) fn pay_positive_counters(
        &mut self,
        effect: &Effect,
        next: &Effect,
    ) -> Option<String> {
        let &Effect::MayPayAnyCounters { player, kind } = effect else {
            return None;
        };
        if !matches!(
            *next,
            Effect::If {
                condition: Condition::Did,
                otherwise: None,
                ..
            } | Effect::Reflexive {
                condition: Some(Condition::Did),
                ..
            }
        ) {
            return None;
        }
        let mut clauses: Vec<String> = self
            .pay_any_counters(player, kind)
            .into_iter()
            .map(|clause| {
                clause
                    .replace("any amount of", "one or more")
                    .replace("any number of", "one or more")
            })
            .collect();
        let after = match *next {
            Effect::If {
                condition, then, ..
            } => self.conditional(condition, then, None, Some(effect)),
            Effect::Reflexive {
                condition,
                ability,
                carrying,
                object,
            } => self.reflexive_with(condition, ability, carrying, object),
            _ => unreachable!("checked above"),
        };
        clauses.extend(after.iter().map(|clause| capitalized(clause)));
        Some(clauses.join(". "))
    }

    /// "You may pay any amount of life."
    pub(super) fn pay_any_life(&mut self, player: Players) -> Vec<String> {
        self.may = true;
        vec![self.clause(player, ("pay", "pays"), |_| "any amount of life".to_owned())]
    }

    /// "You may pay {G} up to three times."
    pub(super) fn pay_up_to(
        &mut self,
        player: Players,
        cost: crate::ManaCost,
        most: u8,
    ) -> Vec<String> {
        self.may = true;
        // "May pay {1} or {2}": once or twice.
        if most == 2 && cost.is_same_as(&crate::ManaCost::generic(cost.generic)) {
            let twice = crate::render::words::mana_text(crate::ManaCost::generic(cost.generic * 2));
            let once = crate::render::words::mana_text(cost);
            return vec![self.clause(player, ("pay", "pays"), |_| format!("{once} or {twice}"))];
        }
        let cost = crate::render::words::mana_text(cost);
        let times = if most == 1 {
            "once".to_owned()
        } else {
            format!("{} times", crate::render::words::number(most))
        };
        vec![self.clause(player, ("pay", "pays"), |_| format!("{cost} up to {times}"))]
    }

    /// What follows "[that player] may pay {1} or {2}" ([`Self::pay_up_to`]): "If that player
    /// doesn't, [effect]. If that player pays only {1}, [effect]." None where `then` is not such a
    /// pair of instructions.
    pub(in crate::render) fn paid_once_or_not(
        &mut self,
        cost: crate::ManaCost,
        then: &Effect,
    ) -> Option<Vec<String>> {
        let Effect::If {
            condition: Condition::Compare(Amount::ThatMany, Comparison::Equal, Amount::Fixed(0)),
            then: unpaid,
            otherwise:
                Some(Effect::If {
                    condition:
                        Condition::Compare(Amount::ThatMany, Comparison::Equal, Amount::Fixed(1)),
                    then: paid_once,
                    otherwise: None,
                }),
        } = then
        else {
            return None;
        };
        let cost = crate::render::words::mana_text(cost);
        let mut clauses = self.effect(unpaid);
        let mut after = self.effect(paid_once);
        for (lead, clauses) in [
            ("if that player doesn't".to_owned(), &mut clauses),
            (format!("if that player pays only {cost}"), &mut after),
        ] {
            if let Some(first) = clauses.first_mut() {
                *first = format!("{lead}, {}", crate::render::words::uncapitalized(first));
            }
        }
        clauses.append(&mut after);
        Some(clauses)
    }

    /// "You may pay {1}{W} any number of times."
    pub(super) fn pay_any_times(&mut self, player: Players, cost: crate::ManaCost) -> Vec<String> {
        self.may = true;
        let cost = crate::render::words::mana_text(cost);
        vec![self.clause(player, ("pay", "pays"), |_| {
            format!("{cost} any number of times")
        })]
    }

    /// "You may pay {E}{E}", and the like.
    pub(super) fn offered_payment(&mut self, player: Players, cost: crate::Cost) -> Vec<String> {
        self.paid_x |= cost.mana.x > 0;
        self.may_pay(player, cost)
    }
}
