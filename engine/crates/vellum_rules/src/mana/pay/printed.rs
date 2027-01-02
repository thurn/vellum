//! Looks up the printed bodies of mana abilities a permanent can activate.
//!
//! Implements: none. Reads characteristics and checks activation conditions.

use crate::card::{Ability, FaceAbility, FaceIx, ManaColor, ObjectAbility};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{State, TriggeredAbility};
use crate::table::{Capability, GameTable, is_consumed, is_instant_mana, is_simple};
use vellum_kernel::Number as _;

use super::super::{changes, resolved::Resolving, sources::allowed};

/// The card, face, index and ability of `ability`, an ability of a card under the merged
/// permanent in `slot` ([`ObjectAbility::Merged`]), if it is a mana ability that makes
/// `color` now. Out of line: only a game with a card that merges has one.
#[cold]
#[inline(never)]
pub(super) fn merged_mana<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
    color: ManaColor,
) -> Option<(L::Card, FaceIx, TriggeredAbility, &'static Ability)> {
    let (card, face, i, a) = s.merged_ability(t, slot, ability)?;
    makes_now(s, t, slot, ability, a, color).then_some((card, face, TriggeredAbility::own(i), a))
}

/// The card, face, ability reference and ability of a granted mana ability that makes `color`.
#[cold]
#[inline(never)]
pub(super) fn granted_mana<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
    k: u8,
    a: &'static Ability,
    color: ManaColor,
) -> Option<(L::Card, FaceIx, TriggeredAbility, &'static Ability)> {
    makes_now(s, t, slot, ability, a, color).then(|| {
        let (_, row) = s.granted_row(slot, k)?;
        let (face, grant) = row.grant_ref().printed(t);
        Some((
            row.card,
            face,
            TriggeredAbility::of(FaceAbility::Grant(grant)),
            a,
        ))
    })?
}

/// The card, face, ability reference and ability of a mana ability lent to the permanent in
/// `slot` from another card ([`ObjectAbility::Lent`]) that makes `color`. Its activation names
/// the lending card's own ability, as a merged permanent's does.
#[cold]
#[inline(never)]
pub(super) fn lent_mana<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
    color: ManaColor,
) -> Option<(L::Card, FaceIx, TriggeredAbility, &'static Ability)> {
    let (card, face, i, a) = s.lent_ability(t, slot, ability)?;
    makes_now(s, t, slot, ability, a, color).then_some((card, face, TriggeredAbility::of(i), a))
}

/// Which mana ability of a source an activation takes, of those that make the color asked for.
#[derive(Clone, Copy, Debug)]
pub(in crate::mana) enum Which {
    /// Any that a payment may activate: never one activated only as an instant (see CR 602.5),
    /// which the payment did not plan.
    Planned,
    /// Such an ability that makes this much mana.
    Makes(u8),
    /// The one that its controller activates at priority.
    Named(ObjectAbility),
}

impl Which {
    /// Whether it may be `ability`, which is `a`.
    pub(super) fn is(self, ability: ObjectAbility, a: &Ability) -> bool {
        match self {
            Which::Planned => !a.timing().needs_priority(),
            Which::Makes(n) => !a.timing().needs_priority() && makes_amount(a) == n,
            Which::Named(named) => ability == named,
        }
    }
}

/// How much mana one activation of the mana ability `a` makes: one for an ability whose kind
/// of mana depends on the game, which says no fixed amount.
fn makes_amount(a: &Ability) -> u8 {
    let produced = a.produces();
    if produced == crate::card::ManaSet::NONE && crate::table::has_dynamic_kinds(a) {
        1
    } else {
        produced.amount
    }
}

/// Whether `a`, an unrestricted mana ability of the permanent in `slot`, makes `color` and its
/// controller may activate it now ([`allowed`]).
pub(super) fn makes_now<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
    color: ManaColor,
) -> bool {
    if !(is_simple(a) || is_consumed(a) || is_instant_mana(a)) {
        return false;
    }
    let made = a.produces();
    let words = || s.ability_words(t, slot, ability);
    let makes_color = made.includes(color)
        || (made == crate::card::ManaSet::NONE
            && crate::table::has_dynamic_kinds(a)
            && changes::dynamic_kinds(s, t, slot, a, &words()) & (1 << color.index()) != 0);
    makes_color && allowed(s, t, slot, a, s.controller(slot), words)
}

/// Whether live effects might change this ability's fixed mana production.
#[inline]
pub(super) fn tap_has_changes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: &Ability,
) -> bool {
    t.can(Capability::ManaChanges)
        && s.has_mana_changes()
        && (t.can(Capability::ManaChangesOne)
            || (ability.produces().amount > 1
                && s.derived(slot).types.intersects(crate::card::Types::LAND)))
}

/// [`tap_has_changes`] for an ability whose cost has {T} only if `tapped`.
pub(super) fn cost_has_changes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: &Ability,
    tapped: bool,
) -> bool {
    if tapped {
        return tap_has_changes(s, t, slot, ability);
    }
    t.can(Capability::ManaChanges) && s.has_mana_changes()
}

/// Resolves the product of an ability whose original kind was already chosen.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(in crate::mana) fn resolve_changed<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    activation: impl FnOnce() -> crate::state::PendingTrigger<L>,
    ability: &'static Ability,
    color: ManaColor,
    words: Option<crate::card::Words>,
    changes: &changes::MatchingChanges<L::Slot>,
    product: changes::Product,
    watched: Option<&mut Resolving<L>>,
) -> Result<[u64; crate::mana::KINDS], Full> {
    let activation = activation();
    let (source, player) = (activation.of.source, activation.of.controller.seat());
    let product = product.replacing(color, u64::from(ability.produces().amount.max(1)));
    let color = if let Some(mana) = product.mana {
        let color = ManaColor::ALL[super::super::solver::lowest_kind(mana.colors)];
        let amount = mana
            .amount
            .checked_mul(product.multiplier)
            .ok_or(Full::here())?;
        let amount = L::Mana::try_from_u64(amount).ok_or(Full::here())?;
        crate::coverage::hit(ability);
        let added = s.add_mana(player, source, color, amount)?;
        sink.note_from(source, added);
        crate::mana::mark(s, t, player, source, color, amount)?;
        crate::interpret::after_mana(s, t, sink, activation, ability, Some(color), words)?;
        color
    } else {
        if product.multiplier > 1 {
            crate::interpret::mana_ability_multiplied(
                s,
                t,
                sink,
                || activation,
                ability,
                color,
                product.multiplier,
                words,
            )?;
        } else {
            crate::interpret::mana_ability(s, t, sink, || activation, ability, color, words)?;
        }
        color
    };
    let source = source.expect("a mana source");
    if let Some(watched) = watched {
        watched.produced(s);
    }
    let added = changes.add_for_single_color(color)?;
    changes::add_extra(s, sink, source, player, added)?;
    changes::ask_any_color(s, source, player, changes.any_color)?;
    Ok(added)
}

/// Chooses among the replacements of a tap ability whose original kinds and amount are fixed
/// by the activation. An ability with dynamic kinds on this path produces exactly one mana.
pub(in crate::mana) fn choose_product<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    (player, slot): (Seat, L::Slot),
    ability: &Ability,
    changes: &changes::MatchingChanges<L::Slot>,
) -> Result<changes::Product, Full> {
    let made = ability.produces();
    let base = (u64::from(made.amount.max(1)), made.colors);
    changes.choose(s, t, sink, (player, slot), base)
}

/// What live effects change of the mana that the permanent in `slot` makes for `ability`, whose
/// cost has {T} only if `tapped`, and the product that `player` chose among their orders: `None`
/// for an ability that a player may pay to stop, whose product is chosen once nobody has.
#[allow(clippy::type_complexity)]
pub(super) fn changes_to<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    (player, slot): (Seat, L::Slot),
    ability: &Ability,
    tapped: bool,
) -> Result<Option<(changes::MatchingChanges<L::Slot>, Option<changes::Product>)>, Full> {
    if !cost_has_changes(s, t, slot, ability, tapped) {
        return Ok(None);
    }
    let removed = if crate::table::is_consumed(ability) {
        crate::bitboard::Bitboard::single(slot)
    } else {
        crate::bitboard::Bitboard::EMPTY
    };
    let changes = changes::of_cost_without(s, t, (player, slot), tapped, removed)?;
    let product = if ability.mana_unless().is_some() {
        None
    } else {
        let to = (player, slot);
        Some(choose_product(s, t, sink, to, ability, &changes)?)
    };
    Ok(Some((changes, product)))
}

/// Adds the mana of `ability` of the permanent in `slot`, whose cost is paid, of the kind `color` or
/// as `changed` says ([`changes_to`]). `None` where a player paid to stop it, and it added none
/// ([`Ability::mana_unless`]). Otherwise the mana other objects added to it.
#[allow(clippy::too_many_arguments)]
pub(super) fn resolve<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    activation: impl Fn() -> crate::state::PendingTrigger<L>,
    (ability, slot): (&'static Ability, L::Slot),
    color: ManaColor,
    words: Option<crate::card::Words>,
    changed: Option<(changes::MatchingChanges<L::Slot>, Option<changes::Product>)>,
    watched: Option<&mut Resolving<L>>,
) -> Result<Option<[u64; crate::mana::KINDS]>, Full> {
    if ability.mana_unless().is_some()
        && crate::interpret::mana_is_stopped(s, t, sink, activation(), ability, words)?
    {
        return Ok(None);
    }
    let Some((live, product)) = changed else {
        crate::interpret::mana_ability(s, t, sink, activation, ability, color, words)?;
        return Ok(Some([0; crate::mana::KINDS]));
    };
    let product = if let Some(product) = product {
        product
    } else {
        let to = (activation().of.controller.seat(), slot);
        choose_product(s, t, sink, to, ability, &live)?
    };
    resolve_changed(
        s, t, sink, activation, ability, color, words, &live, product, watched,
    )
    .map(Some)
}
