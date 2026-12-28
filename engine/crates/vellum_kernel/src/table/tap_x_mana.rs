//! Mana abilities whose cost taps X permanents their controller chooses and whose mana X counts.
//!
//! Implements: none. Recognizes the mana abilities whose cost taps X chosen permanents.

use vellum_card::{
    Ability, AbilityKind, Amount, Chosen, CostAction, CostPart, Kinds, Measure, Zone,
};

/// The permanents that `a` taps X of, where it is a mana ability whose whole cost is {T}, tapping X
/// permanents and at most one payment of life, and X is how much mana it adds: "{T}, Pay 2 life, Tap
/// X untapped tokens you control: Add X mana in any combination of colors."
///
/// The mana solver never activates one, since each set of permanents and each mix of colors would be
/// a plan of its own. Priority offers it, as it does an outlet with a price
/// ([`super::has_price`]), and its controller picks the permanents then: X is how many they pick.
#[inline]
pub fn tap_x_mana(a: &Ability) -> Option<&'static Chosen> {
    // Tested apart, where it is inlined: most abilities a scan reads make no mana.
    if a.kind() != AbilityKind::Mana || !a.cost().chooses() {
        return None;
    }
    tapping(a)
}

#[cold]
#[inline(never)]
fn tapping(a: &Ability) -> Option<&'static Chosen> {
    let (mut taps, mut pays_life) = (false, false);
    let mut chosen = None;
    for part in a.cost().parts() {
        let seen = if *part == CostPart::TAP {
            std::mem::replace(&mut taps, true)
        } else if let CostPart::Life(_) = part {
            std::mem::replace(&mut pays_life, true)
        } else if let CostPart::Chosen(CostAction::Tap, some) = part
            && some.zone == Zone::Battlefield
            && some.measure == Measure::ExactlyX
        {
            chosen.replace(some).is_some()
        } else {
            return None;
        };
        if seen {
            return None;
        }
    }
    let adds_x = !a.product().is_empty()
        && a.product()
            .iter()
            .all(|term| matches!(term.kinds, Kinds::Fixed(_)) && matches!(term.amount, Amount::X));
    (taps && adds_x && a.cost().mana.is_zero() && a.after_mana().is_empty())
        .then_some(chosen)
        .flatten()
}
