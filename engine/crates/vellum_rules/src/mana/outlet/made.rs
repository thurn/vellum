//! The mana that an outlet mana ability adds: the kinds its player chooses among, how much, and what
//! they chose.
//!
//! Implements: none. Reads what `mana::changes` finds a permanent could produce.

use vellum_card::{Amount, Kinds, Term};

use crate::bitboard::Bitboard;
use crate::card::{Ability, ManaColor};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::mana::KINDS;
use crate::mana::changes;
use crate::mana::solver::lowest_kind;
use crate::state::{FirstColors, State};
use crate::table::{GameTable, OutletMana, follows_the_paid, outlet_mana};

/// The kinds of mana the player chooses among as they activate the outlet `a`, a bit per
/// [`ManaColor`]: one bit for an outlet that leaves them no choice.
pub(crate) fn kinds(a: &Ability) -> u8 {
    match outlet_mana(a).expect("an outlet's mana") {
        OutletMana::OneKind { kinds, .. } | OutletMana::ManaValue { kinds, .. } => kinds,
        OutletMana::Each { colors, .. } => colors,
        // Nothing is chosen, so any kind stands for the whole of it.
        OutletMana::Terms(_) => 1,
        // Any of the six types, until the permanent it takes says which ([`kinds_taking`]).
        OutletMana::PaidCouldProduce { .. } => (1 << KINDS) - 1,
    }
}

/// [`kinds`] of the outlet `a` as its cost takes the objects in `paid`, which are still where they
/// were: for "any type the sacrificed land could produce" and "any type that land could produce", the types that land could produce now
/// (see [CR 106.7]): "The type of mana a permanent could produce at any time includes any type of
/// mana that an ability of that permanent would produce if the ability were to resolve at that time".
/// A land that could produce none gives none (see CR 106.5).
///
/// [CR 106.7]: https://yawgatog.com/resources/magic-rules/#R1067
pub(super) fn kinds_taking<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    a: &Ability,
    paid: Bitboard<L::Slot>,
) -> u8 {
    if follows_the_paid(a) {
        (paid.one_per_stack().sole())
            .map_or(0, |taken| changes::permanent_could_produce(s, t, taken))
    } else {
        kinds(a)
    }
}

/// How many colors the player chooses apart for one activation of the outlet `a`.
pub(super) fn colors_chosen(a: &Ability) -> usize {
    match outlet_mana(a) {
        Some(OutletMana::Each { amount, .. }) => amount.into(),
        _ => 1,
    }
}

/// The mana an outlet adds, as its controller chose it: all of one `color`, or one of each color
/// of `first` and one of `color` ([`OutletMana::Each`]).
#[derive(Clone, Copy)]
pub(crate) struct Made {
    pub(super) first: FirstColors,
    pub(super) color: ManaColor,
    /// The player who adds it, chosen already with the color they chose, for an ability that has
    /// its controller choose one ([`Ability::is_for_chosen_player`]). `None` where they are asked
    /// for as the ability resolves, and for any other ability.
    pub(super) to: Option<Seat>,
}

impl Made {
    pub(crate) fn one(color: ManaColor) -> Self {
        Self {
            first: FirstColors::NONE,
            color,
            to: None,
        }
    }

    /// The same mana, added by `player`, whom the controller of the ability chose.
    pub(crate) fn given_to(self, player: Seat) -> Self {
        let to = Some(player);
        Self { to, ..self }
    }

    /// The mana of the outlet `a` with `color` chosen after `first`, or `None` while another color
    /// is still to choose.
    pub(crate) fn chosen(a: &Ability, first: FirstColors, color: ManaColor) -> Option<Self> {
        let to = None;
        (first.count() + 1 == colors_chosen(a)).then_some(Self { first, color, to })
    }

    /// Each mana that the outlet `a` may add with `color` chosen after `first`: one for each set of
    /// the colors still to choose.
    pub(crate) fn completions(a: &Ability, first: FirstColors, color: ManaColor) -> Vec<Self> {
        let mut found = Vec::new();
        let mut open = vec![(first, color, 0)];
        while let Some((first, color, from)) = open.pop() {
            if let Some(made) = Self::chosen(a, first, color) {
                found.push(made);
                continue;
            }
            let first = first.with(color);
            let kinds = kinds(a);
            // Pushed last to first, so that the lowest color is tried first.
            for k in (from..KINDS).rev().filter(|k| kinds & (1 << k) != 0) {
                open.push((first, ManaColor::ALL[k], k));
            }
        }
        found
    }
}

/// How much mana the outlet `a` adds, its cost taking the objects in `paid`, before any effect
/// changes it. Read before the cost is paid, while the objects are where they were.
pub(super) fn amount<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    a: &Ability,
    paid: Bitboard<L::Slot>,
) -> u64 {
    match outlet_mana(a).expect("an outlet's mana") {
        OutletMana::PaidCouldProduce { .. } if kinds_taking(s, t, a, paid) == 0 => 0,
        OutletMana::OneKind { amount, .. }
        | OutletMana::Each { amount, .. }
        | OutletMana::PaidCouldProduce { amount } => amount.into(),
        OutletMana::Terms(terms) => fixed_terms(terms).map(|(_, n)| n).sum(),
        OutletMana::ManaValue { more, .. } => paid_value(s, t, paid).saturating_add(more.into()),
    }
}

/// The mana value of the one object in `paid`.
fn paid_value<L: Layout>(s: &State<L>, t: &GameTable, paid: Bitboard<L::Slot>) -> u64 {
    paid.one_per_stack().fold(0, |all: u64, slot| {
        all.saturating_add(s.mana_value(t, slot))
    })
}

/// The kind and the amount of each of `terms`, the product of an outlet that leaves no choice
/// ([`OutletMana::Terms`]).
pub(in crate::mana) fn fixed_terms(terms: &[Term]) -> impl Iterator<Item = (ManaColor, u64)> {
    terms.iter().map(|term| match *term {
        Term {
            kinds: Kinds::Fixed(kind),
            amount: Amount::Fixed(n),
            ..
        } => (ManaColor::ALL[lowest_kind(kind)], u64::from(n)),
        _ => unreachable!("`outlet_mana` accepts only terms of one kind and a fixed amount"),
    })
}

/// The mana the outlet `a` adds as `made` says, `amount` in all, each kind with how much of it,
/// for one that adds it here rather than through its effect: mana of one kind that nothing
/// restricts is `None`.
pub(super) fn units(
    a: &Ability,
    restricted: bool,
    made: Made,
    amount: u64,
) -> Option<Vec<(ManaColor, u64)>> {
    Some(match outlet_mana(a).expect("an outlet's mana") {
        OutletMana::OneKind { .. } if !restricted => return None,
        OutletMana::OneKind { .. }
        | OutletMana::ManaValue { .. }
        | OutletMana::PaidCouldProduce { .. } => vec![(made.color, amount)],
        OutletMana::Each { .. } => (made.first.iter().chain([made.color]))
            .map(|color| (color, 1))
            .collect(),
        OutletMana::Terms(terms) => fixed_terms(terms).collect(),
    })
}
