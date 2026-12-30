//! The wording of [`Filter::Stat`]: "with mana value 4 or greater", "with power X or less",
//! "with mana value less than or equal to this creature's power".

use super::{Ctx, Noun};
use crate::effect::{Amount, Comparison, Objects};
use crate::filter::{Filter, Stat, StatValue};

impl Ctx {
    /// "Creatures you control with base power and toughness 1/1": the two numbers of `filters`,
    /// read as "all of", said once. Returns false when they do not name both.
    pub(super) fn add_base_power_and_toughness(
        &mut self,
        noun: &mut Noun,
        filters: &[Filter],
        kind: super::Kind,
    ) -> bool {
        let number = |stat| {
            filters
                .iter()
                .find_map(|part| match part.stat_number(stat) {
                    Some((Comparison::Equal, n)) => Some((*part, n)),
                    _ => None,
                })
        };
        let (Some((power, p)), Some((toughness, t))) =
            (number(Stat::BasePower), number(Stat::BaseToughness))
        else {
            return false;
        };
        for &each in filters
            .iter()
            .filter(|&&part| part != power && part != toughness)
        {
            self.add(noun, each, kind);
        }
        noun.suffix(format!("with base power and toughness {p}/{t}"));
        true
    }

    /// Adds "with [stat] [cmp] [value]" to `noun`.
    #[allow(
        clippy::too_many_lines,
        reason = "one arm per value a stat is compared with"
    )]
    pub(super) fn add_stat(
        &mut self,
        noun: &mut Noun,
        stat: Stat,
        cmp: Comparison,
        value: StatValue,
    ) {
        let name = match stat {
            Stat::ManaValue => "mana value",
            Stat::Power => "power",
            Stat::Toughness => "toughness",
            Stat::PowerPlusToughness => "total power and toughness",
            Stat::BasePower => "base power",
            Stat::BaseToughness => "base toughness",
            Stat::PowerParity => "power parity",
        };
        // "A creature card with the same total power and toughness", as the creature that the
        // ability triggered on.
        if stat == Stat::PowerPlusToughness
            && cmp == Comparison::Equal
            && value
                == StatValue::Amount(&Amount::Sum(
                    &Amount::Power(Objects::TriggeredOn),
                    &Amount::Toughness(Objects::TriggeredOn),
                ))
        {
            noun.suffix(format!("with the same {name}"));
            return;
        }
        let phrase = match value {
            // "With an odd mana value".
            StatValue::Odd => {
                noun.suffix(format!("with an odd {name}"));
                return;
            }
            StatValue::Even => {
                noun.suffix(format!("with an even {name}"));
                return;
            }
            StatValue::Number(n) => number_phrase(cmp, &n.to_string()),
            // "With power less than or equal to the number of +1/+1 counters removed this way", of a
            // cost that names no X.
            StatValue::X
                if let Some((kind, crate::Removed::AnyNumber)) = self.counters_removed() =>
            {
                amount_phrase(
                    cmp,
                    &format!("the number of {} counters removed this way", kind.name()),
                )
            }
            StatValue::X => {
                let x = self.x.map_or_else(|| "X".to_owned(), |x| x.to_string());
                number_phrase(cmp, &x)
            }
            StatValue::XPlus(n) => {
                let x = self.x.map_or_else(
                    || format!("X plus {n}"),
                    |x| (u64::from(x) + u64::from(n)).to_string(),
                );
                number_phrase(cmp, &x)
            }
            // An attack trigger's Oracle text names X and says what it is at the end of the
            // sentence, as Guardian Scalelord's "return target nonland permanent card with
            // mana value X or less from your graveyard to the battlefield, where X is this
            // creature's power"; Arcane Proxy's enters trigger says "less than or equal to".
            StatValue::SourcePower
                if stat == Stat::ManaValue
                    && cmp == Comparison::AtMost
                    && self
                        .trigger
                        .is_some_and(|trigger| trigger.event == crate::TriggerEvent::Attacks) =>
            {
                self.x_is = Some(format!("{}'s power", self.this));
                number_phrase(cmp, "X")
            }
            StatValue::SourcePower => {
                let power = format!("{}'s power", self.this);
                amount_phrase(cmp, &power)
            }
            // "With lesser power": than the creature that the trigger's event names first.
            StatValue::TriggeringPower if cmp == Comparison::LessThan => {
                noun.suffix(format!("with lesser {name}"));
                return;
            }
            StatValue::TriggeringPower if cmp == Comparison::MoreThan => {
                noun.suffix(format!("with greater {name}"));
                return;
            }
            StatValue::TriggeringPower => amount_phrase(cmp, "that creature's power"),
            StatValue::OwnPower => amount_phrase(cmp, "its power"),
            StatValue::OwnCounters(kind) => amount_phrase(
                cmp,
                &format!("the number of {} counters on it", kind.name()),
            ),
            StatValue::ControllerGraveyardCount => {
                amount_phrase(cmp, "the number of cards in its controller's graveyard")
            }
            // "For each creature you control with power greater than that creature's base power".
            StatValue::BasePower => {
                let whose = match &self.each {
                    Some(each) => format!("{}'s", each.reference),
                    None => "its".to_owned(),
                };
                amount_phrase(cmp, &format!("{whose} base power"))
            }
            StatValue::Amount(amount)
                if stat == Stat::ManaValue
                    && cmp == Comparison::AtMost
                    && let Some(types) = amount.casters_permanents() =>
            {
                let permanents = super::super::words::plural_types(types);
                amount_phrase(cmp, &format!("the number of {permanents} you control"))
            }
            StatValue::Amount(amount) if stat == Stat::ManaValue && cmp == Comparison::MoreThan => {
                noun.suffix(self.mana_value_above(*amount));
                return;
            }
            // Only a trigger names the mana spent on this permanent as X, as Astelli Reclaimer's
            // enters trigger does. Mockingbird's replacement says "less than or equal to the
            // amount of mana spent to cast this creature".
            StatValue::Amount(
                amount @ crate::Amount::Paid(crate::PaidAmount::ManaSpent(crate::Objects::This)),
            ) if self.trigger.is_none() => {
                let amount = self.amount(*amount);
                amount_phrase(cmp, &amount)
            }
            // A search for an exact mana value can state the sacrificed permanent's value
            // directly, as a search paid for by sacrificing a permanent already does.
            StatValue::Amount(Amount::Plus(n, value @ Amount::ManaValue(Objects::Sacrificed)))
                if stat == Stat::ManaValue && cmp == Comparison::Equal && !self.where_x =>
            {
                amount_phrase(cmp, &format!("{n} plus {}", self.amount(**value)))
            }
            // "Mana value X or less ..., where X is the sacrificed creature's mana value".
            StatValue::Amount(amount) if self.says_x(*amount) => number_phrase(cmp, "X"),
            // In a damage trigger the carried amount is the damage dealt: "with mana value
            // less than or equal to that damage".
            StatValue::Amount(crate::Amount::Carried)
                if matches!(
                    self.trigger.map(|trigger| trigger.event),
                    Some(crate::TriggerEvent::DealsDamage { .. })
                ) =>
            {
                amount_phrase(cmp, "that damage")
            }
            // "Return up to one target creature you control with lesser mana value": than what the
            // ability triggered on.
            StatValue::Amount(crate::Amount::ManaValue(crate::Objects::TriggeredOn))
                if cmp == Comparison::LessThan
                    && !self.trigger.is_some_and(|trigger| {
                        matches!(
                            trigger.event,
                            crate::TriggerEvent::Attacks | crate::TriggerEvent::EntersAttacking
                        )
                    }) =>
            {
                noun.suffix(format!("with lesser {name}"));
                return;
            }
            // "Creature card with lesser toughness": than the creature that died.
            StatValue::Amount(crate::Amount::Toughness(crate::Objects::TriggeredOn))
                if stat == Stat::Toughness && cmp == Comparison::LessThan =>
            {
                noun.suffix(format!("with lesser {name}"));
                return;
            }
            // "With mana value less than or equal to the number of colors of mana spent to cast
            // this creature": on a permanent's trigger without "where X is", name the permanent.
            StatValue::Amount(crate::Amount::Paid(crate::PaidAmount::ColorsSpent))
                if self.trigger.is_some() && !self.where_x =>
            {
                amount_phrase(
                    cmp,
                    &format!("the number of colors of mana spent to cast {}", self.this),
                )
            }
            StatValue::Amount(amount) => {
                let amount = self.amount(*amount);
                amount_phrase(cmp, &amount)
            }
        };
        noun.suffix(format!("with {name} {phrase}"));
    }

    /// Adds what "not [inner]" says of a stat where a lower bound reads better than a negated
    /// upper one: "with mana value 7 or greater". Returns whether it did.
    pub(super) fn add_negated_stat(&mut self, noun: &mut Noun, inner: Filter) -> bool {
        let Filter::Stat {
            stat: Stat::ManaValue,
            cmp: Comparison::AtMost,
            value,
        } = inner
        else {
            return false;
        };
        match value {
            StatValue::Number(n) if n < i8::MAX => {
                noun.suffix(format!("with mana value {} or greater", n + 1));
            }
            StatValue::Amount(amount) => noun.suffix(self.mana_value_above(*amount)),
            StatValue::Number(_)
            | StatValue::X
            | StatValue::XPlus(_)
            | StatValue::SourcePower
            | StatValue::TriggeringPower
            | StatValue::OwnPower
            | StatValue::OwnCounters(_)
            | StatValue::BasePower
            | StatValue::ControllerGraveyardCount
            | StatValue::Odd
            | StatValue::Even => {
                return false;
            }
        }
        true
    }
}

/// A comparison with a number or X: "4 or less", "4 or greater", "4", "greater than 4".
fn number_phrase(cmp: Comparison, n: &str) -> String {
    match cmp {
        Comparison::AtMost => format!("{n} or less"),
        Comparison::AtLeast => format!("{n} or greater"),
        Comparison::Equal => n.to_owned(),
        Comparison::MoreThan => format!("greater than {n}"),
        Comparison::LessThan => format!("less than {n}"),
        Comparison::Prime => "a prime number".to_owned(),
    }
}

/// A comparison with an amount said in words: "less than or equal to this creature's power",
/// "equal to the number of charge counters on this artifact".
fn amount_phrase(cmp: Comparison, amount: &str) -> String {
    match cmp {
        Comparison::AtMost => format!("less than or equal to {amount}"),
        Comparison::AtLeast => format!("greater than or equal to {amount}"),
        Comparison::Equal => format!("equal to {amount}"),
        Comparison::MoreThan => format!("greater than {amount}"),
        Comparison::LessThan => format!("less than {amount}"),
        Comparison::Prime => "a prime number".to_owned(),
    }
}
