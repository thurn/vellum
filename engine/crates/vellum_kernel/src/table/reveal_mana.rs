//! Mana abilities whose cost reveals any number of cards and whose mana counts them.
//!
//! Implements: none. Recognizes the mana abilities whose cost reveals chosen cards.

use vellum_card::{
    Ability, AbilityKind, Amount, Chosen, CostAction, CostPart, Kinds, Measure, Objects, Term, Zone,
};

/// What a mana ability that reveals any number of cards for its cost makes ([`reveal_mana`]).
#[derive(Clone, Copy, Debug)]
pub struct RevealMana {
    /// The cards in its controller's hand it may reveal.
    pub cards: &'static Chosen,
    /// The kind of mana it makes, as a bit of a [`vellum_card::ManaSet`].
    pub kind: u8,
    /// How much mana each card revealed adds.
    pub each: u8,
}

/// What `a` makes where it is a mana ability whose whole cost is {T} and revealing any number of
/// cards from its controller's hand, and which adds as much mana of one kind for each card
/// revealed: "{T}: Reveal any number of cards with {X} in their mana cost in your hand. Add
/// {C}{C} for each card revealed this way." The mana solver plans one activation for each number
/// of cards, and reveals as few as a payment needs. At priority its controller picks them.
#[inline]
pub fn reveal_mana(a: &Ability) -> Option<RevealMana> {
    // Tested apart, where it is inlined: most abilities a scan reads make no mana.
    if a.kind() != AbilityKind::Mana || !a.cost().chooses() {
        return None;
    }
    revealing(a)
}

fn revealing(a: &Ability) -> Option<RevealMana> {
    let ([CostPart::TAP, CostPart::Chosen(CostAction::Reveal, cards)]
    | [CostPart::Chosen(CostAction::Reveal, cards), CostPart::TAP]) = a.cost().parts()
    else {
        return None;
    };
    let [
        Term {
            kinds: Kinds::Fixed(kind),
            amount: Amount::Times(each, Amount::Count(Objects::Paid(CostAction::Reveal))),
            ..
        },
    ] = a.product()
    else {
        return None;
    };
    (cards.zone == Zone::Hand
        && cards.measure == Measure::AtLeast(0)
        && kind.is_power_of_two()
        && *each > 0
        && a.cost().mana.is_zero()
        && a.after_mana().is_empty())
    .then_some(RevealMana {
        cards,
        kind: *kind,
        each: *each,
    })
}
