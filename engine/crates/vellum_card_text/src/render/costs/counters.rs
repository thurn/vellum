//! Costs paid with life or the payer's own counters, energy above all: "{E}{E}", "X {E}" and "an
//! amount of {E} equal to its mana value" (see CR 107.14).

use crate::cost::{Chosen, Cost, CostAction, CostPart, Removed};
use crate::effect::{Amount, Objects};
use crate::filter::Filter;
use crate::render::Ctx;
use crate::render::filters::{Kind, on_battlefield_or_exiled};
use crate::render::words::{counted, list, mana_text, number};
use crate::{AbilityKind, CounterKind, Words, Zone};

/// The least energy that Oracle text says as a number before one symbol.
const WORDED_ENERGY: u8 = 6;

impl Ctx {
    /// `counters` "from a permanent you control or suspended card you own", for a part of a cost
    /// that removes them from what `filter` accepts in either zone
    /// ([`CostPart::remove_counter_from_permanent_or_suspended`]).
    pub(super) fn permanent_or_suspended(
        &mut self,
        counters: &str,
        filter: Filter,
    ) -> Option<String> {
        let (permanents, cards) = on_battlefield_or_exiled(filter)?;
        let (permanent, card) = (Kind::Permanent, Kind::Card(None));
        let permanent = self.noun(permanents, permanent).indefinite(permanent);
        let card = self.noun(cards, card).singular(card);
        Some(format!(
            "{counters} from {permanent} you control or {card} you own"
        ))
    }
}

/// Counter symbols for a payment, or the amount and kind for a counter with no symbol. A payment of no
/// energy is "0 {E}", since no symbol would say what is paid.
pub fn counter_payment(kind: CounterKind, count: u8) -> String {
    if kind == CounterKind::Ticket && count > 0 {
        return "{TK}".repeat(usize::from(count));
    }
    if kind != CounterKind::Energy {
        let name = kind.name();
        return counted(
            count,
            &format!("{name} counter"),
            &format!("{name} counters"),
        );
    }
    if count == 0 {
        "0 {E}".to_owned()
    } else if count >= WORDED_ENERGY {
        // "Pay eight {E}", "Pay fifty {E}": no card writes a longer run of symbols than five.
        let word = match count {
            30 => "thirty".to_owned(),
            40 => "forty".to_owned(),
            50 => "fifty".to_owned(),
            60 => "sixty".to_owned(),
            70 => "seventy".to_owned(),
            80 => "eighty".to_owned(),
            90 => "ninety".to_owned(),
            _ => number(count),
        };
        format!("{word} {{E}}")
    } else {
        "{E}".repeat(usize::from(count))
    }
}

/// What the counters of `kind` are called after an amount: "{E}", "poison counters".
fn counters(kind: CounterKind) -> String {
    if kind == CounterKind::Energy {
        "{E}".to_owned()
    } else {
        format!("{} counters", kind.name())
    }
}

/// What "Pay X {E}" pays ([`CostPart::PayCountersX`]): "X {E}".
pub(super) fn x_counter_payment(kind: CounterKind) -> String {
    format!("X {}", counters(kind))
}

/// The payer's own counters that a part of an activation cost takes: "{E}{E}" or "X {E}". None for
/// any other part.
pub fn own_counters_paid(part: &CostPart) -> Option<String> {
    if let CostPart::PayCounters(kind, n) = *part {
        Some(counter_payment(kind, n))
    } else if let CostPart::PayCountersX(kind) = *part {
        Some(x_counter_payment(kind))
    } else {
        None
    }
}

/// What a player pays for a cost an effect offers, as the object of "pay": "{4}", "2 life",
/// "{E}{E}{E}", "{2} and 2 life". Mana comes first, then each part in the order printed.
pub(in crate::render) fn paid(cost: Cost) -> String {
    let mut paid = Vec::new();
    if !cost.mana.is_zero() || cost.parts().is_empty() {
        paid.push(mana_text(cost.mana));
    }
    for part in cost.parts() {
        paid.push(match *part {
            CostPart::Life(n) => format!("{n} life"),
            CostPart::PayCounters(kind, n) => counter_payment(kind, n),
            CostPart::This(_)
            | CostPart::LifeFor(_)
            | CostPart::LifeX
            | CostPart::GenericFor(_)
            | CostPart::ManaForOthersInGraveyard(_)
            | CostPart::ManaForEach(..)
            | CostPart::PayCountersFor(..)
            | CostPart::PayCountersX(_)
            | CostPart::Chosen(..)
            | CostPart::Loyalty(_)
            | CostPart::LoyaltyX
            | CostPart::OneOf(_)
            | CostPart::DiscardHand
            | CostPart::RevealHand
            | CostPart::GetPoison(_)
            | CostPart::StickerKicker
            | CostPart::Mill(_)
            | CostPart::ExileTop(_)
            | CostPart::ExileTopOfGraveyard { .. }
            | CostPart::Choose(_)
            | CostPart::Materials(_)
            | CostPart::DiscardAtRandom(_)
            | CostPart::DiscardAtRandomX
            | CostPart::RollDie(_)
            | CostPart::SpendOnlyOnXColors(_)
            | CostPart::SpendOnlyOnX(_)
            | CostPart::ItsManaCost
            | CostPart::OpponentGainsLife(_)
            | CostPart::EachOtherPlayerGainsLife(_)
            | CostPart::TargetOpponentDraws(_)
            | CostPart::ManaCostOf(_)
            | CostPart::PaidCardManaCost
            | CostPart::GenericMana(_)
            | CostPart::Granter(_)
            | CostPart::UnattachFromSource(_)
            | CostPart::Behold(_)
            | CostPart::BeholdAndExile(_)
            | CostPart::BeholdMany { .. } => {
                unreachable!("the load check accepts only mana, life and counters")
            }
        });
    }
    list(&paid, "and")
}

/// How many counters a cost removes, before their name: "two", "X", "any number of", "all", or "one
/// or more" where the ability says that the number can't be 0 (`least`).
pub(super) fn removed_words(removed: Removed, least: u8) -> String {
    match removed {
        Removed::AnyNumber if least > 0 => "one or more".to_owned(),
        Removed::Exactly(n) => number(n),
        Removed::X => "X".to_owned(),
        Removed::AnyNumber => "any number of".to_owned(),
        Removed::All => "all".to_owned(),
        Removed::For(_) => "that many".to_owned(),
    }
}

/// Whether the cost of `ability` says itself that its X can't be 0: "Remove one or more +1/+1
/// counters from this creature".
pub(super) fn removes_one_or_more(ability: &crate::Ability) -> bool {
    ability.least_x() > 0
        && (matches!(
            ability.cost().removes_counted(),
            Some((_, Removed::AnyNumber))
        ) || ability.cost().removes_x_among().is_some())
}

impl Ctx {
    /// What the cost of the ability being written removes, where the card leaves the number of
    /// counters open and the effect may count them ([`PaidAmount::CountersPaid`]).
    pub(in crate::render) fn counters_removed(&self) -> Option<(CounterKind, Removed)> {
        let ability = self.ability?;
        let cost = ability.cost();
        cost.removes_counted()
            .or_else(|| Some((cost.removes_x_among()?, Removed::X)))
            .or_else(|| Some((cost.removes_all_from_granter()?, Removed::All)))
    }

    /// How many counters "from among" permanents says: "Remove one or more +1/+1 counters from
    /// among creatures you control" where X can't be 0, and otherwise "X".
    pub(super) fn x_among(&self) -> &'static str {
        if self.ability.is_some_and(|a| a.least_x() > 0) {
            "one or more"
        } else {
            "X"
        }
    }

    /// "X counters from an artifact or creature you control", all of them from one permanent
    /// ([`CostAction::RemoveCountersFromOne`]), where
    /// `number` says how many.
    pub(in crate::render) fn counters_from_one(&mut self, number: &str, chosen: Chosen) -> String {
        let counters = if number == "one" {
            "counter"
        } else {
            "counters"
        };
        let number = if number == "one" { "a" } else { number };
        let permanent = (self.noun(chosen.filter, Kind::Permanent)).indefinite(Kind::Permanent);
        format!("{number} {counters} from {permanent} you control")
    }

    /// "For each storage counter removed this way", what [`PaidAmount::CountersPaid`] counts in an
    /// ability whose cost removes counters.
    pub(in crate::render) fn for_each_removed(&self) -> Option<String> {
        let (kind, _) = self.counters_removed()?;
        Some(format!("for each {} counter removed this way", kind.name()))
    }

    /// Whether [`PaidAmount::CountersPaid`] is "that many" or "that much": of any number of
    /// counters, or "one or more" from among permanents, which the cost calls a number, unless the
    /// ability calls it X. Of all of them it is "the number of pain counters
    /// removed this way".
    pub(in crate::render) fn names_number_removed(&self) -> bool {
        (self.counters_removed()).is_some_and(|(_, removed)| removed == Removed::AnyNumber)
            || !self.where_x
                && (self.ability).is_some_and(|ability| {
                    ability.least_x() > 0 && ability.cost().removes_x_among().is_some()
                })
    }

    /// "{E} for each creature you control", of a count of permanents, and "an amount of {E}
    /// equal to" any other number.
    pub(in crate::render) fn energy_counted(&mut self, count: Amount) -> String {
        if let Amount::Count(
            &objects @ Objects::All {
                zone: Zone::Battlefield,
                ..
            },
        ) = count
        {
            return format!("{{E}} for each {}", self.one_of_counted(objects));
        }
        format!("an amount of {{E}} equal to {}", self.amount(count))
    }

    /// "An amount of {E} equal to that card's mana value" ([`CostPart::PayCountersFor`]), as the
    /// object of "pay".
    pub(in crate::render) fn counters_for(&mut self, kind: CounterKind, amount: Amount) -> String {
        let counters = counters(kind);
        format!("an amount of {counters} equal to {}", self.amount(amount))
    }

    /// "Pay an amount of {E} equal to its mana value".
    pub(super) fn pay_counters_for(&mut self, kind: CounterKind, amount: Amount) -> String {
        format!("pay {}", self.counters_for(kind, amount))
    }
}

/// What a cost that removes counters from permanents its player chooses takes: "two +1/+1 counters
/// from among artifacts you control" ([`super::render_counters_among`]), or where one permanent gives
/// them all, `count` being the X announced, "three counters from an artifact or creature you
/// control". Read through text changes.
pub fn render_counters_taken(
    action: CostAction,
    chosen: Chosen,
    count: u16,
    words: &Words,
) -> Option<String> {
    if let CostAction::RemoveCounter(kind) = action {
        return super::render_counters_among(kind, chosen, words);
    }
    let mut ctx = Ctx {
        words: *words,
        ..Ctx::bare(AbilityKind::Spell)
    };
    let count = number(u8::try_from(count).unwrap_or(u8::MAX));
    (action == CostAction::RemoveCountersFromOne).then(|| ctx.counters_from_one(&count, chosen))
}
