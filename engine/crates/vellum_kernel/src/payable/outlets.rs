//! Outlet mana abilities: those whose controller makes a choice that a payment never makes by
//! itself, of the objects their cost takes or of the player who gets their mana.
//!
//! Implements: none. Recognizes the mana abilities that a payment activates only as its player says.

use vellum_card::{
    Ability, AbilityKind, Amount, Chosen, Cost, CostAction, CostPart, Filter, Kinds, Measure,
    Objects, Term, Zone,
};

use super::ANY_COLOR;
use crate::pending::{MOST_OUTLET_CARDS, MOST_OUTLET_COLORS, MOST_OUTLET_PAID};

/// What an outlet mana ability's cost takes besides mana, `{T}` and its source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutletCost {
    /// One permanent sacrificed or exiled, or untapped for mana that it could produce
    /// ([`follows_the_paid`]), up to [`MOST_OUTLET_PAID`] tapped, one card exiled from a
    /// hand or discarded, or up to [`MOST_OUTLET_CARDS`] exiled from a graveyard.
    One(CostAction, Chosen),
    /// Forage's two ways to pay (see CR 701.61a): three cards exiled from a graveyard, or a
    /// Food sacrificed. They take objects of different zones, so the first object chosen says
    /// which way is paid.
    Forage(&'static [Cost]),
    /// Collecting evidence (see CR 701.59a): cards of a graveyard with this much total mana value
    /// or more ([`Measure::TotalManaValue`]). The player ends the choice themselves, once the
    /// cards reach it.
    Evidence(Chosen),
    /// No object: the cost is `{T}` alone, and what the player chooses is who gets the mana, as
    /// "{T}: Choose a player. That player adds one mana of any color they choose." says
    /// ([`Ability::is_for_chosen_player`]).
    NoObject,
}

/// [`OutletCost::NoObject`] as a way to pay that takes none of the permanents.
const NO_OBJECT: Chosen = Chosen {
    zone: Zone::Battlefield,
    filter: Filter::Not(&Filter::Any),
    other: true,
    measure: Measure::Count(0),
};

impl OutletCost {
    /// Every way to pay it, in the order printed.
    pub fn ways(self) -> impl Iterator<Item = (CostAction, Chosen)> {
        let (one, costs) = match self {
            Self::One(action, chosen) => (Some((action, chosen)), &[][..]),
            Self::Forage(costs) => (None, costs),
            Self::Evidence(chosen) => (Some((CostAction::Exile, chosen)), &[][..]),
            Self::NoObject => (Some((CostAction::Tap, NO_OBJECT)), &[][..]),
        };
        one.into_iter()
            .chain(costs.iter().filter_map(|cost| match cost.parts() {
                [CostPart::Chosen(action, chosen)] => Some((*action, *chosen)),
                _ => None,
            }))
    }

    /// Whether some way to pay it takes cards from a graveyard or a hand.
    pub fn takes_cards(self) -> bool {
        self.ways()
            .any(|(_, chosen)| chosen.zone != Zone::Battlefield)
    }
}

/// The mana an outlet mana ability adds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutletMana {
    /// `amount` mana of one kind, any of `kinds` chosen as it is activated: "Add {C}{C}", "Add one
    /// mana of any color" or "Add {B}{B} or {G}{G}".
    OneKind { kinds: u8, amount: u8 },
    /// `amount` mana, each of any of `colors` chosen apart, at most [`MOST_OUTLET_COLORS`]: "Add
    /// three mana in any combination of {R} and/or {G}".
    Each { colors: u8, amount: u8 },
    /// The mana of every term, each of one kind and a fixed amount: "Add {B}{R}".
    Terms(&'static [Term]),
    /// Mana of one kind, any of `kinds` chosen as it is activated, as much as the mana value of the
    /// permanent its cost sacrificed or exiled, and `more`: "Add X mana of any one color, where X
    /// is 1 plus the exiled creature's mana value."
    ManaValue { kinds: u8, more: u8 },
    /// `amount` mana of one type, any that the permanent its cost sacrificed or untapped could produce
    /// ([`Kinds::PaidCouldProduce`]), and none where it could produce none: "Add one mana of any
    /// type the sacrificed land could produce." No payment activates it by itself
    /// ([`follows_the_paid`]).
    PaidCouldProduce { amount: u8 },
}

/// Whether the types of mana that `a` makes are those the permanent its cost sacrifices or untaps
/// could produce. Such an outlet is activated at priority alone, as one with a price is
/// ([`has_price`]): a payment that activated it would give up a land, or give an opponent an
/// untapped one, which is for the player to decide.
#[inline]
pub fn follows_the_paid(a: &Ability) -> bool {
    (a.product().iter()).any(|term| term.kinds == Kinds::PaidCouldProduce)
}

/// What the cost of an outlet mana ability takes: a mana ability whose cost has one
/// [`CostPart::Chosen`] part that sacrifices or exiles one permanent on the battlefield, taps up to
/// [`MOST_OUTLET_PAID`], discards one card or exiles one from a hand, or `{T}` and one of these:
/// forage, one card exiled from a graveyard, as Molt Tender's "{T}, Exile a card from your
/// graveyard: Add one mana of any color" has, several, as Sunken Palace's "{1}{U}, {T}, Exile seven
/// cards from your graveyard: Add {U}" has, up to [`MOST_OUTLET_CARDS`], or collecting evidence of at most
/// [`MOST_OUTLET_CARDS`], which cards of mana value 1 reach in that many. An ability whose mana
/// goes to a player its controller chooses is an outlet too where its cost is `{T}` alone.
///
/// The cost may also have `{T}`, mana without {X} ([`has_price`]) and the sacrifice of its source.
/// The ability adds mana that [`outlet_mana`] can say.
/// [`outlet_takes`] says how many objects each way takes.
#[inline]
pub fn outlet_part(a: &Ability) -> Option<OutletCost> {
    if a.kind() != AbilityKind::Mana || !(a.cost().may_choose() || a.is_for_chosen_player()) {
        return None;
    }
    cost_of(a)
}

/// Whether the cost of the outlet mana ability `a` has mana, which is paid first. Such an outlet
/// is activated at priority alone, never in the middle of a payment.
#[inline]
pub fn has_price(a: &Ability) -> bool {
    !a.cost().mana.is_zero()
}

/// [`outlet_part`] of a mana ability that asks for a choice. Out of line, so that the
/// callers that ask it of every ability are small.
#[cold]
#[inline(never)]
fn cost_of(a: &Ability) -> Option<OutletCost> {
    if a.cost().mana.x != 0 {
        return None;
    }
    // Every part but {T} and the sacrifice of the source, each of which may be there once.
    let mut taken = None;
    let (mut taps, mut sacrifices_itself) = (false, false);
    for part in a.cost().parts() {
        let seen = if *part == CostPart::TAP {
            std::mem::replace(&mut taps, true)
        } else if *part == CostPart::SACRIFICE {
            std::mem::replace(&mut sacrifices_itself, true)
        } else {
            taken.replace(part).is_some()
        };
        if seen {
            return None;
        }
    }
    let Some(part) = taken else {
        let no_object = taps && !sacrifices_itself && a.is_for_chosen_player();
        return (no_object && outlet_mana(a).is_some()).then_some(OutletCost::NoObject);
    };
    let cost = if let CostPart::Chosen(action, chosen) = part {
        if part.evidence().is_some() {
            OutletCost::Evidence(*chosen)
        } else {
            OutletCost::One(*action, *chosen)
        }
    } else if let CostPart::OneOf(costs) = part
        && part.is_forage()
        && costs.len() == 2
    {
        OutletCost::Forage(costs)
    } else {
        return None;
    };
    let valid_part = match cost {
        // Even without {T}, each activation consumes a distinct graveyard card.
        OutletCost::One(CostAction::Exile, chosen) if chosen.zone == Zone::Graveyard => {
            chosen.measure == Measure::Count(1)
                || matches!(chosen.measure, Measure::Count(2..=MOST_OUTLET_CARDS))
                    && taps
                    && !sacrifices_itself
        }
        OutletCost::One(action @ (CostAction::Exile | CostAction::Discard), chosen) => {
            (chosen.zone == Zone::Hand
                || action == CostAction::Exile && chosen.zone == Zone::Battlefield)
                && chosen.measure == Measure::Count(1)
        }
        OutletCost::One(CostAction::Untap, chosen) => {
            follows_the_paid(a)
                && chosen.zone == Zone::Battlefield
                && chosen.measure == Measure::Count(1)
        }
        OutletCost::One(action, chosen) => {
            matches!(action, CostAction::Sacrifice | CostAction::Tap)
                && chosen.zone == Zone::Battlefield
                && matches!(
                    (action, chosen.measure),
                    (_, Measure::Count(1))
                        | (CostAction::Tap, Measure::Count(2..=MOST_OUTLET_PAID))
                )
        }
        OutletCost::Forage(_) | OutletCost::NoObject => taps && !sacrifices_itself,
        OutletCost::Evidence(chosen) => {
            taps && !sacrifices_itself
                && evidence_taken(&chosen).is_some_and(|n| (1..=MOST_OUTLET_CARDS).contains(&n))
        }
    };
    (valid_part && outlet_mana(a).is_some()).then_some(cost)
}

/// The mana the outlet mana ability `a` adds, or `None` for a product no outlet adds. One that
/// does more than add mana ([`Ability::after_mana`]) adds unrestricted mana of one kind.
pub fn outlet_mana(a: &Ability) -> Option<OutletMana> {
    // What the cost took is read as the amount of mana alone, before the cost is paid.
    if a.names_paid() {
        return None;
    }
    let one_or_colors = |kinds: u8| kinds.is_power_of_two() || kinds & !ANY_COLOR == 0;
    let set = a.produces();
    if set.colors != 0 {
        let supported = one_or_colors(set.colors);
        let plain = a.spend().is_none() || a.after_mana().is_empty();
        return (supported && plain).then_some(OutletMana::OneKind {
            kinds: set.colors,
            amount: set.amount,
        });
    }
    match a.product() {
        [
            Term {
                kinds: Kinds::Fixed(kinds),
                amount:
                    amount @ (Amount::ManaValue(Objects::Paid(action))
                    | Amount::Plus(_, Amount::ManaValue(Objects::Paid(action)))),
                uniform,
            },
        ] => {
            let more = if let Amount::Plus(more, _) = amount {
                *more
            } else {
                0
            };
            let one_kind =
                kinds.is_power_of_two() || *uniform && *kinds != 0 && kinds & !ANY_COLOR == 0;
            (takes_a_permanent(a, *action) && one_kind).then_some(OutletMana::ManaValue {
                kinds: *kinds,
                more,
            })
        }
        [
            Term {
                kinds: Kinds::PaidCouldProduce,
                amount: Amount::Fixed(amount),
                ..
            },
        ] => (takes_a_permanent(a, CostAction::Sacrifice) || a.cost().chosen_untap().is_some())
            .then_some(OutletMana::PaidCouldProduce { amount: *amount }),
        [
            Term {
                kinds: Kinds::Fixed(colors),
                amount: Amount::Fixed(amount),
                uniform: false,
            },
        ] if !colors.is_power_of_two() => (one_or_colors(*colors)
            && (1..=MOST_OUTLET_COLORS).contains(amount))
        .then_some(OutletMana::Each {
            colors: *colors,
            amount: *amount,
        }),
        terms => (!terms.is_empty()
            && terms.iter().all(|term| {
                matches!(term, Term { kinds: Kinds::Fixed(kind), amount: Amount::Fixed(_), .. }
                    if kind.is_power_of_two())
            }))
        .then_some(OutletMana::Terms(terms)),
    }
}

/// Whether the cost of `a` takes a permanent off the battlefield by `action`, a sacrifice or an
/// exile, so that the permanent's mana value may say how much mana it adds.
fn takes_a_permanent(a: &Ability, action: CostAction) -> bool {
    (action == CostAction::Sacrifice && a.cost().chosen_sacrifice().is_some())
        || (action == CostAction::Exile && a.cost().chosen_exile().is_some())
}

/// How many objects an activation of an outlet mana ability takes, by the way `part` of paying
/// it ([`OutletCost::ways`]): two for "Tap two untapped creatures you control: Add one mana of
/// any color." For evidence, the fewest it may take, 1 ([`evidence_taken`]), and 0 for
/// [`OutletCost::NoObject`].
#[inline]
pub fn outlet_takes(part: &Chosen) -> u32 {
    if evidence_taken(part).is_some() {
        return 1;
    }
    let Measure::Count(n) = part.measure else {
        unreachable!("`outlet_part` accepts only a count of objects, or evidence")
    };
    n.into()
}

/// The evidence that the way `part` of paying an outlet's cost collects, if it is that.
#[inline]
pub fn evidence_taken(part: &Chosen) -> Option<u8> {
    if let Measure::TotalManaValue(n) = part.measure {
        Some(n)
    } else {
        None
    }
}

/// Whether `a` is an outlet mana ability ([`outlet_part`]).
#[inline]
pub fn is_outlet_mana(a: &Ability) -> bool {
    outlet_part(a).is_some()
}
