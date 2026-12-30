//! The number shape: one of the numbers offered, set and then confirmed.
//!
//! Its first purpose is the value of X
//! ([CR 601.2b](https://yawgatog.com/resources/magic-rules/#R6012b): "If the spell has a
//! variable cost that will be paid as it's being cast (such as an {X} in its mana cost; see
//! rule 107.3), the player announces the value of that variable"). The prompt opens at the
//! least value, says the value on its button beside Cancel, and works out what each makes the spell cost
//! ([CR 601.2f](https://yawgatog.com/resources/magic-rules/#R6012f): "The total cost is the
//! mana cost or alternative cost (as determined in rule 601.2b), plus all additional costs and
//! cost increases, and minus all cost reductions"), with what the engine's default payment of
//! it would tap marked. Its answer continues the cast it is announced for.
//!
//! Its second is how many of a cost's Phyrexian symbols are paid with 2 life
//! ([CR 107.4f](https://yawgatog.com/resources/magic-rules/#R1074f): "A Phyrexian mana symbol
//! represents a cost that can be paid either with one mana of its color or by paying 2 life").
//! As Arena's "Select Cost" draws it (`g_Oit-lEcs4 10:46`), the prompt shows the cost symbol
//! by symbol, and a click on a Phyrexian symbol switches it between mana and life; the value
//! is how many are paid with life, and a symbol switches only to a value the decision offers.

use vellum_engine::card::{Prompt, Purpose};
use vellum_engine::sorting;
use vellum_messages::{Arg, Msg};

use super::held::labelled;
use super::held::{Clicked, Run, Step};
use super::{
    ButtonId, ButtonKind, Click, CostSymbol, Marked, Phyrexian, PromptButton, PromptView, ShapeBody,
};
use crate::protocol::{Candidate, DecisionView};
use crate::protocol::{ObjectId, mana_text};
use crate::script::{Mark, Subject};

/// The state of a prompt of the number shape.
#[derive(Clone, Debug)]
pub struct Number {
    purpose: Purpose,
    /// Current value and inclusive maximum for a contiguous range.
    range: Option<(u64, u64)>,
    /// The numbers offered, ascending.
    values: Vec<Value>,
    /// The one set, by its place among `values`.
    at: usize,
    confirm: Msg,
    /// The button that takes back the cast the number is announced for, where it may be.
    cancel: Option<Msg>,
    /// For the Phyrexian symbols of a cost: the cost symbol by symbol, each with whether it
    /// is paid with life (always false for a symbol that only mana pays). Empty otherwise.
    symbols: Vec<(String, bool)>,
    /// The letter of the color whose symbols a rule lets life pay for, as it does for Phyrexian
    /// ones: "B" for "For each {B} in a cost, you may pay 2 life rather than pay that mana."
    life_color: Option<char>,
}

/// A number the decision offers.
#[derive(Clone, Debug)]
struct Value {
    n: u64,
    /// Its candidate.
    index: u16,
    /// What it means, where it means more than itself: the total cost an X makes.
    detail: Option<String>,
    /// The permanents the engine's default payment at this value would tap.
    taps: Vec<ObjectId>,
}

impl Number {
    /// The state the number prompt of `record`, for `purpose` of `decision`, opens in.
    pub fn open(purpose: Purpose, decision: &DecisionView, record: &Prompt) -> Option<Number> {
        let mut values: Vec<Value> = (decision.candidates.iter().enumerate())
            .filter_map(|(i, candidate)| {
                let Candidate::Number { n } = candidate.option else {
                    return None;
                };
                let payment = candidate.payments.first();
                Some(Value {
                    n,
                    index: u16::try_from(i).ok()?,
                    detail: payment.and_then(|payment| payment.cost.clone()),
                    taps: payment.map_or_default(|p| p.taps.clone()),
                })
            })
            .collect();
        sorting::by_key(&mut values, |value| value.n);
        let phyrexian = purpose == Purpose::PhyrexianCost;
        // A bid opens at the high bid, below which there is nothing to choose: that passes. A
        // range of other numbers opens at the least one that may be chosen.
        let least = match purpose {
            Purpose::BidLife => record.count.checked_sub(1).map(u64::from),
            Purpose::ChooseNumber if record.count > 0 => Some(u64::from(record.count)),
            _ => None,
        };
        let range = match decision.prompt.body {
            ShapeBody::Number {
                range_max: Some(max),
                ..
            } => Some((least.unwrap_or(0), max)),
            _ => None,
        };
        values.extend(least.map(|n| Value {
            n,
            index: 0,
            detail: None,
            taps: Vec::new(),
        }));
        let mut number = (range.is_some() || !values.is_empty()).then(|| Number {
            purpose,
            range,
            values,
            at: 0,
            confirm: decision.prompt.words.confirm.clone(),
            cancel: ((phyrexian
                || matches!(
                    purpose,
                    Purpose::X
                        | Purpose::Replicate
                        | Purpose::PayMoreForCounters
                        | Purpose::RepeatedCost
                        | Purpose::Multikicker
                        | Purpose::Squad
                        | Purpose::RemoveCountersForReduction
                ))
                && decision.cancellable)
                .then(|| decision.prompt.words.cancel.clone()),
            symbols: if phyrexian {
                cost_symbols(&mana_text(record.cost))
            } else {
                Vec::new()
            },
            life_color: if phyrexian {
                life_color(record.count)
            } else {
                None
            },
        })?;
        if let Some(value) = number.values.first() {
            number.pay_first_with_life(value.n);
        }
        Some(number)
    }

    /// Pays the first `n` symbols that life can pay for with life and the rest with mana.
    fn pay_first_with_life(&mut self, n: u64) {
        let mut left = n;
        let color = self.life_color;
        for (symbol, life) in &mut self.symbols {
            *life = pays_with_life(symbol, color) && left > 0;
            left -= u64::from(*life);
        }
    }

    /// The place among `values` of the value that switching the symbol at `index` of the
    /// cost leaves, if life can pay for that symbol and the decision offers the value.
    fn switched(&self, index: usize) -> Option<usize> {
        let (symbol, life) = self.symbols.get(index)?;
        if !pays_with_life(symbol, self.life_color) {
            return None;
        }
        let n = self.values[self.at].n;
        let to = if *life {
            n.checked_sub(1)?
        } else {
            n.checked_add(1)?
        };
        self.values.iter().position(|value| value.n == to)
    }

    pub fn click(&mut self, click: Click) -> Clicked {
        if let Some((value, max)) = &mut self.range {
            return match click {
                Click::Number { n, on: None } if n <= *max && n != *value => {
                    *value = n;
                    Clicked::Changed
                }
                Click::Button {
                    button: ButtonId::Confirm,
                } => Clicked::Answers(Run::new(self.purpose, [Step::Number(*value)]).continuing()),
                _ => Clicked::Same,
            };
        }
        match click {
            Click::Number { n, on: None } => {
                match self.values.iter().position(|value| value.n == n) {
                    Some(at) if at != self.at => {
                        self.at = at;
                        self.pay_first_with_life(n);
                        Clicked::Changed
                    }
                    _ => Clicked::Same,
                }
            }
            Click::Entry { index } => match self.switched(usize::from(index)) {
                Some(at) => {
                    self.at = at;
                    let life = &mut self.symbols[usize::from(index)].1;
                    *life = !*life;
                    Clicked::Changed
                }
                None => Clicked::Same,
            },
            Click::Button {
                button: ButtonId::Confirm,
            } => {
                let index = self.values[self.at].index;
                Clicked::Answers(Run::new(self.purpose, [Step::Index(index)]).continuing())
            }
            _ => Clicked::Same,
        }
    }

    /// The cards to mark while `value` is set: those its payment would tap, or what combat damage is
    /// assigned to. "For each of those creatures, its controller may pay {1} or {2}" marks the
    /// creature that this payment is for, among those the spell targets.
    fn marks(&self, value: &Value, about: &[ObjectId]) -> Vec<Marked> {
        let suggested = if self.purpose == Purpose::CombatDamage {
            about
        } else {
            &value.taps
        };
        let selected = if self.purpose == Purpose::PayUpTo {
            about
        } else {
            &[]
        };
        let each = |slots: &[ObjectId], mark: Mark| -> Vec<Marked> {
            let on = |&slot| Marked {
                on: Subject::Object { slot },
                mark,
            };
            slots.iter().map(on).collect()
        };
        [
            each(suggested, Mark::Suggested),
            each(selected, Mark::Selected),
        ]
        .concat()
    }

    pub fn show(&self, view: &mut PromptView) {
        let range_value;
        let value = if let Some((n, _)) = self.range {
            range_value = Value {
                n,
                index: 0,
                detail: None,
                taps: Vec::new(),
            };
            &range_value
        } else {
            &self.values[self.at]
        };
        view.marks = self.marks(value, &view.about);
        let count = i64::try_from(value.n).unwrap_or(i64::MAX);
        // Replicate and counter payments say the amount on the button. Phyrexian
        // payment shows it through its symbols. Other number prompts have a caption, which
        // the button for X draws under its label inside it ("Pay" over "X = 2",
        // `0VsYGs88NXA 55:32.5`).
        view.buttons = vec![PromptButton {
            id: ButtonId::Confirm,
            label: match self.purpose {
                Purpose::Replicate if value.n != 0 => Msg::prompt_replicate_confirm(count),
                Purpose::PayMoreForCounters if value.n != 0 => {
                    Msg::prompt_pay_more_for_counters_confirm(count)
                }
                Purpose::RepeatedCost if value.n != 0 => Msg::prompt_repeated_cost_confirm(count),
                Purpose::Multikicker if value.n != 0 => Msg::prompt_multikicker_confirm(count),
                Purpose::Squad if value.n != 0 => Msg::prompt_squad_confirm(count),
                Purpose::RemoveCountersForReduction if value.n != 0 => {
                    Msg::prompt_remove_counters_for_reduction_confirm(count)
                }
                Purpose::PayAnyCounters => Msg::prompt_pay_any_counters_confirm(
                    i64::try_from(value.n)
                        .map_or_else(|_| Arg::from(value.n.to_string()), Arg::from),
                ),
                Purpose::PayAnyLife => Msg::prompt_pay_any_life_confirm(
                    i64::try_from(value.n)
                        .map_or_else(|_| Arg::from(value.n.to_string()), Arg::from),
                ),
                Purpose::PayUpTo if value.n == 0 => Msg::prompt_decline(),
                Purpose::BidLife if self.values.iter().any(|least| least.n == value.n) => {
                    Msg::prompt_bid_life_pass()
                }
                Purpose::BidLife => Msg::prompt_bid_life_confirm(count),
                Purpose::PayUpTo => Msg::prompt_pay_up_to_confirm(count),
                Purpose::AssistPay => Msg::prompt_assist_pay_confirm(count),
                Purpose::PutCounters => Msg::prompt_put_counters_confirm(count),
                _ => self.confirm.clone(),
            },
            caption: match self.purpose {
                Purpose::CombatDamage | Purpose::ChooseNumber => Msg::literal(value.n.to_string()),
                Purpose::PhyrexianCost
                | Purpose::Replicate
                | Purpose::PayMoreForCounters
                | Purpose::RepeatedCost
                | Purpose::Multikicker
                | Purpose::Squad
                | Purpose::RemoveCountersForReduction
                | Purpose::PayAnyCounters
                | Purpose::PayAnyLife
                | Purpose::BidLife
                | Purpose::PayUpTo
                | Purpose::AssistPay
                | Purpose::PutCounters => Msg::default(),
                _ => Msg::prompt_x_value(count),
            },
            enabled: true,
            primary: true,
            kind: ButtonKind::Other,
        }];
        if let Some(cancel) = &self.cancel {
            view.buttons
                .push(labelled(ButtonId::Cancel, cancel.clone(), true, false));
        }
        view.body = ShapeBody::Number {
            // A range with a least value above zero sends it as its one value.
            values: if (self.range).is_some_and(|_| self.values.is_empty()) {
                Vec::new()
            } else {
                self.values.iter().map(|value| value.n).collect()
            },
            range_max: self.range.map(|(_, max)| max),
            value: value.n,
            detail: value.detail.clone().map(Msg::Literal),
            symbols: (self.symbols.iter().enumerate())
                .map(|(i, (symbol, life))| CostSymbol {
                    symbol: symbol.clone(),
                    phyrexian: pays_with_life(symbol, self.life_color).then(|| Phyrexian {
                        life: *life,
                        enabled: self.switched(i).is_some(),
                    }),
                })
                .collect(),
        };
    }
}

/// The symbols of `cost`, written as Oracle text writes costs ("{1}{B/P}{B/P}"), each paid
/// with mana for now.
fn cost_symbols(cost: &str) -> Vec<(String, bool)> {
    (cost.split_inclusive('}'))
        .filter(|symbol| symbol.starts_with('{'))
        .map(|symbol| (symbol.to_owned(), false))
        .collect()
}

/// Whether life can pay for `symbol`: a Phyrexian one, such as "{B/P}", or one with a half of
/// `color`, such as "{B}" or "{B/R}", where a rule lets it.
fn pays_with_life(symbol: &str, color: Option<char>) -> bool {
    symbol.ends_with("/P}") || color.is_some_and(|color| symbol.contains(color))
}

/// The letter of the color that a prompt's `count` names, as [`Purpose::PhyrexianCost`] says.
fn life_color(count: u16) -> Option<char> {
    let index = usize::from(count.checked_sub(1)?);
    ['W', 'U', 'B', 'R', 'G'].get(index).copied()
}
