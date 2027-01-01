//! The life and energy a spell or ability still takes once its mana is paid, which its caster keeps
//! when they pay that mana with mana abilities that take life or energy, as "{T}, Pay 1 life: Add one mana of
//! any color." does (see CR 119.4): a player with 3 life who casts a spell that costs {1} and
//! 3 life cannot pay the {1} with 1 of them. A player with two energy counters who activates an
//! ability that costs {1} and {E}{E} cannot pay the {1} with "{T}, Pay {E}: Add one mana of any
//! color" either (see CR 118.3).
//!
//! Implements: none. Reads the costs `casting::parts` and `casting::phyrexian` pay.
//!
//! Only a game whose cards have a mana ability that takes life or energy asks
//! ([`Capability::LifeOrUnlimitedMana`]).

use crate::card::{Castings, Cost, CostPart, Face};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, UnsignedNumber as _};
use crate::mana::Paying;
use crate::mana::toll::Toll;
use crate::state::{Casting, CounterKind, ObjectRef, StackEntry, StackItem, State};
use crate::table::{Capability, GameTable};
use vellum_card::Zone;
use vellum_kernel::Number as _;

use super::cost_choice;
use super::given_replicate;
use super::parts;
use super::steps::top;

/// The life `parts` take, with `x` as the X of "Pay X life" or as what an amount of life was
/// worked out to be (`steps::activate` keeps both as the X of the ability).
fn life<'a>(parts: impl IntoIterator<Item = &'a CostPart>, x: u16) -> u16 {
    parts
        .into_iter()
        .map(|part| {
            if let CostPart::Life(n) = *part {
                u16::from(n)
            } else if matches!(part, CostPart::LifeX | CostPart::LifeFor(_)) {
                x
            } else {
                0
            }
        })
        .fold(0, u16::saturating_add)
}

/// The life and energy `parts` take with `x` as their X.
fn toll<'a>(parts: impl IntoIterator<Item = &'a CostPart>, x: u16) -> Toll {
    parts.into_iter().fold(Toll::NONE, |sum, part| {
        let energy = if let CostPart::PayCounters(CounterKind::Energy, n) = *part {
            n.into()
        } else if matches!(part, CostPart::PayCountersX(CounterKind::Energy)) {
            x
        } else {
            0
        };
        sum.and(Toll {
            life: life([part], x),
            energy,
        })
    })
}

/// The life and energy the parts of `cost`, an ability's, take with `x` as its X.
#[inline]
pub(super) fn of_cost(t: &GameTable, cost: &Cost, x: u64) -> Toll {
    if !t.can(Capability::LifeOrUnlimitedMana) {
        return Toll::NONE;
    }
    toll(cost.parts(), u16::try_from(x).unwrap_or(u16::MAX))
}

/// The life the parts of `cost`, an ability's, take with `x` as its X, whatever the game's mana
/// abilities take.
pub(super) fn life_of(cost: &Cost, x: u64) -> u16 {
    life(cost.parts(), u16::try_from(x).unwrap_or(u16::MAX))
}

/// The life and energy the costs of casting `face` with the options `costs` and an X of `x` take, Phyrexian
/// symbols aside.
#[inline]
pub(super) fn of_face(t: &GameTable, face: &Face, costs: Castings, x: u64) -> Toll {
    if !t.can(Capability::LifeOrUnlimitedMana)
        || face.additional_cost.is_empty() && costs.is_empty()
    {
        return Toll::NONE;
    }
    let grants = t.keyed_grants();
    toll(
        face.cost_parts(costs, grants),
        u16::try_from(x).unwrap_or(u16::MAX),
    )
}

/// The life and energy all the parts of the cost of the spell or ability `entry` take, paid already or not,
/// and what the permission to cast a spell from a graveyard asks for beside them.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face of the spell being paid for"
)]
fn all<L: Layout>(s: &State<L>, t: &GameTable, entry: &StackEntry<L>, free: bool) -> Toll {
    match entry.item {
        StackItem::Spell {
            object,
            card,
            face,
            costs,
            ..
        } => of_face(t, t.def(card).face(face), costs, entry.x.to_u64())
            .and_life(super::graveyard::life_owed(s, t, object).into())
            .and(for_mana(s, t, object)),
        // {0} was paid rather than every part of the cost.
        StackItem::Activated { .. } if free => Toll::NONE,
        StackItem::Activated { .. } => entry
            .ability_in(t)
            .map_or(Toll::NONE, |a| of_cost(t, a.cost(), entry.x.to_u64())),
        StackItem::Triggered { .. } => Toll::NONE,
    }
}

/// The energy the spell `object` is cast for rather than its mana cost
/// ([`super::counters_for_mana`]), which is paid after the mana of its other costs.
fn for_mana<L: Layout>(s: &State<L>, t: &GameTable, object: ObjectRef<L>) -> Toll {
    if !t.can(Capability::PlayerCounters) {
        return Toll::NONE;
    }
    match s.counters_for_cost(object) {
        Some((CounterKind::Energy, count)) => Toll {
            life: 0,
            energy: count.into(),
        },
        Some(_) | None => Toll::NONE,
    }
}

/// The life and energy the parts of the cost of `entry`, on top of the stack, take after its mana is paid:
/// none for an ability whose parts are paid before its mana ([`parts::mana_before_parts`]).
#[inline]
pub(crate) fn after_mana<L: Layout>(s: &State<L>, t: &GameTable, entry: &StackEntry<L>) -> Toll {
    if !t.can(Capability::LifeOrUnlimitedMana) || !mana_first(s, t, entry) {
        return Toll::NONE;
    }
    all(s, t, entry, false)
}

fn mana_first<L: Layout>(s: &State<L>, t: &GameTable, entry: &StackEntry<L>) -> bool {
    !matches!(entry.item, StackItem::Activated { .. }) || parts::mana_before_parts(s, t)
}

/// What the choices of the casting `c` add to what `entry` takes: 2 life for each symbol
/// paid with life, those of a granted replicate among them, the life its targets add, the life or
/// energy of the alternative it chose of a choice of costs, and that of a replicate cost as often as it is paid.
#[cold]
#[inline(never)]
fn chosen<L: Layout>(s: &State<L>, t: &GameTable, entry: &StackEntry<L>, c: &Casting<L>) -> Toll {
    let choice = (c.cost_choice())
        .and_then(|i| cost_choice::of_entry(t, entry).get(usize::from(i)))
        .map_or(Toll::NONE, |cost| of_cost(t, cost, 0));
    let replicated = if c.replicates.is_zero() {
        Toll::NONE
    } else {
        super::replicate::energy_of(t, entry, c.replicates.to_u64())
    };
    let tax = if let StackItem::Spell { object, .. } = entry.item
        && c.from == Zone::Command
    {
        super::commander::life_tax(s, t, object.slot)
    } else {
        0
    };
    choice
        .and_life(tax.into())
        .and(replicated)
        .and_life(2 * (c.symbols_for_life() + given_replicate::symbols_for_life(s, t, entry)))
        .and_life(c.target_life.into())
}

/// The life the cost of the spell or ability `entry` takes beside the symbols of a color that `c`
/// may still choose to pay with life ([`super::color_for_life`]), whatever the game's mana
/// abilities take: its parts, the alternative chosen of a choice of costs, the Phyrexian symbols
/// chosen, those of a granted replicate among them, what its targets add, and what a permission to
/// cast it asks.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face of the spell being paid for"
)]
pub(super) fn beside<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
) -> u64 {
    let x = u16::try_from(entry.x.to_u64()).unwrap_or(u16::MAX);
    let parts = match entry.item {
        StackItem::Spell {
            card, face, costs, ..
        } => life(
            t.def(card).face(face).cost_parts(costs, t.keyed_grants()),
            x,
        ),
        StackItem::Activated { .. } if c.pays_nothing() => 0,
        StackItem::Activated { .. } => entry.ability_in(t).map_or(0, |a| life(a.cost().parts(), x)),
        StackItem::Triggered { .. } => 0,
    };
    let choice = (c.cost_choice())
        .and_then(|i| cost_choice::of_entry(t, entry).get(usize::from(i)))
        .map_or(0, |cost| life(cost.parts(), 0));
    let asked = if let StackItem::Spell { object, .. } = entry.item {
        let for_mana = super::life_for_mana::owed(s, t, entry);
        let tax = if c.from == Zone::Command {
            super::commander::life_tax(s, t, object.slot)
        } else {
            0
        };
        u64::from(super::graveyard::life_owed(s, t, object))
            + u64::from(tax)
            + for_mana.map_or(0, u64::from)
    } else {
        0
    };
    // A cast for life marks itself with a count of Phyrexian symbols, which it has none of.
    let symbols = if super::life_for_mana::owed(s, t, entry).is_some() {
        0
    } else {
        2 * u64::from(c.phyrexian_life())
    };
    let repeated = 2 * u64::from(given_replicate::symbols_for_life(s, t, entry));
    u64::from(parts) + u64::from(choice) + asked + symbols + repeated + u64::from(c.target_life)
}

/// Records the life just paid to activate the ability on top of the stack, which `c` activated, for
/// a card that reads it ([`vellum_card::PaidAmount::LifePaidToActivate`]). [`printed_life`] reads most
/// abilities' from their cost, so only one that took another amount is recorded: life paid for its
/// Phyrexian mana symbols (see CR 107.4f) or for a color of mana, an alternative of a choice of
/// costs, life its targets added, or none, for an ability activated without paying its cost.
#[cold]
#[inline(never)]
pub(super) fn record_life_paid<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<(), Full> {
    let entry = top(s);
    if !matches!(entry.item, StackItem::Activated { .. }) {
        return Ok(());
    }
    let for_color = c.life_for().map_or(0, |(_, symbols)| symbols);
    let paid = beside(s, t, entry, c) + 2 * u64::from(for_color);
    if paid == printed_life(t, entry) {
        return Ok(());
    }
    s.record_life_paid(u32::try_from(paid).unwrap_or(u32::MAX))
}

/// The life the parts of the cost of the activated ability `entry` take, by its announced X.
fn printed_life<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> u64 {
    (entry.ability_in(t)).map_or(0, |a| life_of(a.cost(), entry.x.to_u64()).into())
}

/// The life paid to activate the ability `entry`, which is on the stack or was as it left it
/// ([`record_life_paid`]).
pub(crate) fn life_paid<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> u64 {
    (entry.life_paid()).map_or_else(|| printed_life(t, entry), u64::from)
}

/// The life that casting `face` of the card in `slot` with the options `costs` takes beside any
/// symbols paid with life: [`beside`] before the spell is on the stack, where the targets being
/// tried add `life`.
#[cold]
#[inline(never)]
pub(super) fn beside_cast<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
    life_added: u8,
) -> u64 {
    let choice = cost_choice::life_of_least(
        s,
        t,
        player,
        slot,
        Some((face, costs)),
        face.additional_cost,
        life_added,
    );
    let parts = life(face.cost_parts(costs, t.keyed_grants()), 0);
    let for_mana = if super::life_for_mana::is_granted(t, costs)
        || (costs.is_free_alone()
            && super::life_for_mana::may_replace_mana(t)
            && super::legal::face_costs_life(s, t, player, slot, face))
    {
        let settled = super::costs::defined_x::settled(s, t, player, slot, face);
        settled.as_ref().unwrap_or(face).cost.mana_value()
    } else {
        0
    };
    let asked = super::graveyard::graveyard_life_cost(s, t, player, slot).unwrap_or(0);
    let tax = super::commander::life_owed(s, t, player, slot);
    [
        tax.into(),
        parts,
        choice,
        for_mana.into(),
        asked.into(),
        life_added.into(),
    ]
    .into_iter()
    .map(u64::from)
    .sum()
}

/// The payment of the mana of the spell or ability on top of the stack, which `c` is casting.
#[inline]
pub(super) fn paying<L: Layout>(s: &State<L>, t: &GameTable, c: &Casting<L>) -> Paying<L> {
    if c.assisting().is_some() {
        return super::assist::paying(s, t, c);
    }
    let entry = top(s);
    let paying = Paying::of_cast(s, t, entry, c);
    if !t.can(Capability::LifeOrUnlimitedMana) || !mana_first(s, t, entry) {
        return paying;
    }
    paying.owing_all(all(s, t, entry, c.pays_nothing()).and(chosen(s, t, entry, c)))
}

/// `paying`, a payment for `entry` that no part of its cost has been paid for yet, as `c` makes
/// its choices.
#[inline]
pub(super) fn before<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
    paying: Paying<L>,
) -> Paying<L> {
    if !t.can(Capability::LifeOrUnlimitedMana) {
        return paying;
    }
    paying.owing_all(all(s, t, entry, c.pays_nothing()).and(chosen(s, t, entry, c)))
}
