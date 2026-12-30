//! Mana abilities whose cost removes as many counters from their source as their controller says,
//! and whose mana counts them.
//!
//! Implements: none. Recognizes the mana abilities whose cost removes a number of counters.

use vellum_card::{Ability, AbilityKind, Amount, CostAction, CounterKind, Kinds, PaidAmount, Term};

/// The kind of the counters that `a` removes where it is a mana ability whose cost is removing X
/// or any number of counters from its source, with or without {T} and a mana price without {X}
/// ("{1}, Remove X storage counters from this land"), and whose mana counts them ("Add X mana in
/// any combination of {B} and/or {R}", "Add {W} for each storage counter removed this way", "Add an
/// amount of {C} equal to X plus one").
///
/// The mana solver plans one activation for each number of counters and prefers the plan that
/// removes the fewest. At priority its controller says how many. Without {T} it can be activated
/// again and again, but one activation that removes the counters of two makes as much mana for
/// one price, so a payment activates it once.
#[inline]
pub fn counted_removal(a: &Ability) -> Option<CounterKind> {
    // Tested apart, where it is inlined: most abilities a scan reads make no mana.
    if a.kind() != AbilityKind::Mana {
        return None;
    }
    removing(a)
}

fn removing(a: &Ability) -> Option<CounterKind> {
    let kind = a.cost().removes_x()?;
    let parts = a.cost().parts().len();
    let alone = parts == 1 || (parts == 2 && a.cost().does(CostAction::Tap));
    let counts = |term: &Term| {
        matches!(
            term.amount,
            Amount::X | Amount::Paid(PaidAmount::CountersPaid) | Amount::Plus(_, Amount::X)
        )
    };
    // Only the last term may ask for the kinds of its mana: the number of counters is not kept
    // while the player chooses them.
    let asks_last = a.product().split_last().is_some_and(|(_, before)| {
        (before.iter()).all(|term| matches!(term.kinds, Kinds::Fixed(k) if k.is_power_of_two()))
    });
    let known =
        (a.product().iter()).all(|term| counts(term) || matches!(term.amount, Amount::Fixed(_)));
    (alone
        && asks_last
        && known
        && a.product().iter().any(counts)
        && a.cost().mana.x == 0
        && a.after_mana().is_empty())
    .then_some(kind)
}

/// How much mana a term of such an ability makes for `removed` counters.
#[inline]
pub fn counted_term(amount: Amount, removed: u64) -> u64 {
    if let Amount::Fixed(n) = amount {
        u64::from(n)
    } else if let Amount::Plus(n, _) = amount {
        removed.saturating_add(n.into())
    } else {
        removed
    }
}

/// The least number of counters for which such an ability makes mana: 0 where it makes some for
/// none, as "Add {B}, then add an additional {B} for each charge counter removed this way" and "Add
/// an amount of {C} equal to X plus one" do.
pub fn least_removed(a: &Ability) -> u8 {
    let for_none = |term: &Term| {
        matches!(
            term.amount,
            Amount::Fixed(1..) | Amount::Plus(1.., Amount::X)
        )
    };
    u8::from(!a.product().iter().any(for_none))
}
