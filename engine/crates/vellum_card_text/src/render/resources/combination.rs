use crate::effect::{Amount, PaidAmount};
use crate::mana::{ManaColor, Term};
use crate::render::Ctx;
use crate::render::words::{list, number, symbol};

/// Oracle lists the choices when there are at most three. Two kinds of mana
/// have one choice for each possible count of the first kind, from zero to
/// `amount`. Three or more kinds already give six choices at two mana.
///
/// The phrase "of colors" covers all five colors in [CR 106.1a]:
/// "There are five colors of mana: white, blue, black, red, and green."
///
/// [CR 106.1a]: https://yawgatog.com/resources/magic-rules/#R1061a
pub(super) fn phrase(amount: u8, kinds: &[ManaColor]) -> Option<String> {
    if amount < 2 || kinds.len() < 2 || (amount == 2 && kinds.len() == 2) {
        return None;
    }
    Some(format!(
        "{} mana in any combination of {}",
        number(amount),
        choices(kinds)
    ))
}

/// The kinds a combination may have: "{U} and/or {R}", or "colors" for all five.
pub(super) fn choices(kinds: &[ManaColor]) -> String {
    if kinds.len() == 5 && !kinds.contains(&ManaColor::Colorless) {
        "colors".to_owned()
    } else {
        let symbols: Vec<_> = kinds.iter().map(|&kind| symbol(kind).to_owned()).collect();
        list(&symbols, "and/or")
    }
}

/// Every way to choose `n` of `kinds` with repeats, each in the order of `kinds` and the
/// choices in that order too: {W}{W}, {W}{U}, {U}{U}.
pub(super) fn every(kinds: &[ManaColor], n: usize) -> Vec<Vec<ManaColor>> {
    if n == 0 {
        return vec![Vec::new()];
    }
    let mut out = Vec::new();
    for (i, &kind) in kinds.iter().enumerate() {
        for mut rest in every(&kinds[i..], n - 1) {
            rest.insert(0, kind);
            out.push(rest);
        }
    }
    out
}

impl Ctx {
    /// A term of a mana ability's product that counts the counters its cost removes: "{W} for each
    /// storage counter removed this way", "X mana in any combination of {B} and/or {R}" and "X mana
    /// of any one color", the X that the cost announces. "Add {B}, then add an additional {B} for
    /// each charge counter removed this way" has one after a fixed term.
    pub(super) fn counted_removal_term(&self, term: Term, kinds: &[ManaColor]) -> Option<String> {
        match (term.amount, kinds) {
            (Amount::Paid(PaidAmount::CountersPaid), [kind]) => {
                Some(format!("{} {}", symbol(*kind), self.for_each_removed()?))
            }
            (Amount::Plus(more, Amount::X), [kind]) => Some(format!(
                "an amount of {} equal to X plus {}",
                symbol(*kind),
                super::super::words::number(more)
            )),
            (Amount::X, [_, _, ..]) if !term.uniform => {
                Some(format!("X mana in any combination of {}", choices(kinds)))
            }
            (Amount::X, [_, _, _, _, _]) if term.uniform => {
                Some("X mana of any one color".to_owned())
            }
            _ => None,
        }
    }
}
