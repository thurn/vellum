//! Evaluated terms and concrete outcome enumeration for `mana::rich`.
//!
//! Implements: none. Enumerates mana assignments for rich mana abilities.

use vellum_card::AlsoPays;
use vellum_kernel::{Number, UnsignedNumber};

use crate::bitboard::Bitboard;
use crate::card::{Ability, AbilityKind, Amount, CostAction, Limit, ManaCost, ObjectAbility};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Derived, State};
use crate::table::{
    Capability, GameTable, counted_removal, counted_term, is_bare_mana_price, is_consumed,
    is_consumed_with_mana_price, is_energy_price, is_exert_price, is_life_price, is_tap_for_mana,
    is_tap_with_mana_price, is_untap_with_mana_price, put_counter, removed_counter, reveal_mana,
};

use super::super::announced;
use super::super::changes::{self, ChangeScan, MatchingChanges, Product};
use super::super::firsts::{FirstPrices, FirstUse};
use super::super::limits::ExhaustUse;
use super::super::remembered::{self, Paying};
use super::super::sources::{allowed, can_tap, may_be_sacrificed_for_mana, may_sacrifice_for_mana};
use super::super::toll::Toll;
use super::super::{KINDS, max_extras};
use super::super::{counted, reveal};
use super::additions::{record_additions, sets_of_colors};
use super::repeats::{counter_repeats, life_or_unlimited, push_repeated};
use super::{Extra, RichActivation};
use crate::continuous::ability_cost::mana_life_added;
use crate::continuous::ability_cost_part::adds;
use crate::continuous::rule_change::{SpendsToActivate, spends_on_ability};

/// One evaluated term of a mana ability's product: `amount` units of mana of `kinds`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(in crate::mana) struct EvaluatedTerm<M> {
    pub(in crate::mana) kinds: u8,
    pub(in crate::mana) amount: M,
    pub(in crate::mana) uniform: bool,
}

/// A concrete outcome of activating one member of an extra class.
#[derive(Clone, Copy, Debug)]
pub(super) struct Outcome<M> {
    pub(super) activation: usize,
    pub(super) unrestricted: [M; KINDS],
    pub(super) restricted: [M; KINDS],
}

/// Whether the whole cost of the mana ability `a` is mana, life or both, so that a permanent tapped
/// for another ability can still pay it.
fn pays_beside_tap(a: &Ability) -> bool {
    is_bare_mana_price(a)
        || ((is_life_price(a) || put_counter(a).is_some()) && !a.cost().does(CostAction::Tap))
}

/// Collects the rich activations of a permanent the plain source scan could not represent.
/// Reuses the activation buffer when another source in its class already owns the same list.
/// Returns whether any activation makes restricted mana. `scan` finds the mana changes in force
/// once for every source of the payment.
#[inline]
#[allow(clippy::too_many_arguments)]
pub(in crate::mana) fn collect_extra<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    d: &Derived<L>,
    paying: Paying<L>,
    firsts: FirstPrices,
    scan: Option<&ChangeScan<L>>,
    extras: &mut Vec<Extra<L>>,
    activations: &mut Vec<RichActivation<L::Mana>>,
) -> Result<bool, Full> {
    let can_tap = can_tap(s, t, player, slot, d);
    // Most tapped permanents have no mana ability without {T}, and none of theirs is read: over
    // half of the permanents a payment asks about leave here, before the call.
    // A {Q} mana ability has a mana price, so PricedMana covers it here. Check
    // whether its source can untap only when we find that cost (see CR 107.6).
    if !can_tap
        && (d.controller != player
            || !t.can_either(Capability::SacrificeAlternative, Capability::PricedMana)
            || !may_be_sacrificed_for_mana(s, t, slot)
            || may_sacrifice_for_mana(s, t, slot).next().is_none())
    {
        return Ok(false);
    }
    let changes = if !can_tap {
        MatchingChanges::default()
    } else if let Some(scan) = scan {
        scan.matching(s, t, slot)?
    } else if s.has_mana_changes() {
        changes::matching(s, t, (s.controller(slot), slot))?
    } else {
        MatchingChanges::default()
    };
    collect_usable(
        s,
        t,
        player,
        slot,
        d,
        paying,
        firsts,
        can_tap,
        &changes,
        extras,
        activations,
    )
}

/// [`collect_extra`] for a permanent that may activate a mana ability now.
#[cold]
#[inline(never)]
/// How often `a` on `slot` can repeat in one payment: `Some((count, unlimited))` for a repeating
/// extra, or `None` for a single activation (skip when `count == 0`).
fn repeat_count<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    (obj_ability, limit, a): (ObjectAbility, Limit, &Ability),
    (paying, special, counters): (Paying<L>, bool, Option<u64>),
) -> Option<(u64, bool)> {
    if special && let Some(n) = life_or_unlimited(s, t, player, slot, paying, a, limit) {
        return Some((n, true));
    }
    if let Some(n) = counters.filter(|_| !a.cost().does(CostAction::Tap)) {
        // Each token in a stack has its own counters and can activate separately (see CR 111.1).
        return Some((s.multiplicity(slot).saturating_mul(n), false));
    }
    if limit != Limit::None && pays_beside_tap(a) {
        let left = super::super::limits::uses_left(s, t, slot, obj_ability, limit);
        return Some((s.multiplicity(slot).saturating_mul(left), false));
    }
    None
}

#[allow(clippy::too_many_arguments)]
fn collect_usable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    d: &Derived<L>,
    paying: Paying<L>,
    firsts: FirstPrices,
    can_tap: bool,
    changes: &MatchingChanges<L::Slot>,
    extras: &mut Vec<Extra<L>>,
    activations: &mut Vec<RichActivation<L::Mana>>,
) -> Result<bool, Full> {
    activations.clear();
    // The life a static ability adds to the cost of each (see CR 601.2f), which the player must
    // have (see CR 119.4).
    let life_added = u16::from(mana_life_added(s, t, slot));
    let has_life = life_added == 0 || paying.life_for_mana(s, t, player) >= life_added.into();
    let sacrifices = |a| adds(s, t, player, slot, a);
    let intrinsic = if can_tap && has_life && !sacrifices(&vellum_card::INTRINSIC_MANA[0]) {
        s.intrinsic_mana(t, slot)
    } else {
        0
    };
    // Few permanents reach this with a land's own mana, and the loop over the kinds is a cost.
    if intrinsic != 0 {
        let intrinsic_products = if intrinsic != 0 && changes.can_replace() {
            changes.products((1, intrinsic))
        } else {
            Vec::new()
        };
        let plain_product = Product {
            mana: None,
            multiplier: changes.multiplier,
            recolored: 0,
        };
        for k in (0..KINDS).filter(|k| intrinsic & (1 << k) != 0) {
            let act = RichActivation {
                ability: None,
                original_kind: 1 << k,
                replacement: None,
                price: ManaCost::NONE,
                terms: [EvaluatedTerm::default(); 8],
                own_term_count: 0,
                term_count: 0,
                type_produced: L::Mana::ZERO,
                consumed: false,
                untaps: false,
                restricted: false,
                reserved: [0; KINDS],
                colored: false,
                rider: false,
                conditional: false,
                limited: false,
                exerts: false,
                exhaust: ExhaustUse::None,
                first: FirstUse::None,
                removes: None,
                puts: None,
                counted: false,
                counts_others: false,
                doubles_unspent: 0,
                doubles_multiplier: 1,
                number: 0,
                spare: 0,
                fewer: false,
                x: 0,
                toll: Toll::NONE.and_life(life_added),
                damage: 0,
            };
            let prices = firsts.prices(s, t, slot, false, &|begins| {
                let a = &vellum_card::INTRINSIC_MANA[k];
                crate::continuous::ability_cost::reduced_mana_at(s, t, player, slot, a, 0, begins)
            });
            let (products, base) = if changes.can_replace() {
                (intrinsic_products.as_slice(), Some((1, 1 << k)))
            } else {
                (std::slice::from_ref(&plain_product), None)
            };
            for (price, first) in prices.into_iter().flatten() {
                let act = RichActivation {
                    price,
                    first,
                    ..act
                };
                for &product in products {
                    let own = [(1 << k, 1, false)];
                    record_activation(act, &own, changes, base, product, activations)?;
                }
            }
        }
    }
    let special = t.can(Capability::LifeOrUnlimitedMana);
    let reads_restrictions = paying.reads_restrictions(t);
    let mut has_restricted = false;
    // A tapped permanent activates only a mana ability without {T}, which few faces have.
    let abilities = if can_tap {
        s.abilities(t, slot)
    } else {
        may_sacrifice_for_mana(s, t, slot)
    };
    for (obj_ability, a) in abilities {
        if a.kind() != AbilityKind::Mana
            || sacrifices(a)
            || (!can_tap && a.cost().does(CostAction::Tap))
            || (a.cost().untaps() && !super::super::sources::can_untap(s, t, player, slot, d))
            || a.timing().needs_priority()
            || !allowed(s, t, slot, a, player, || {
                s.ability_words(t, slot, obj_ability)
            })
            || super::super::limits::used_up(s, t, slot, obj_ability, a)
            || (paying.exhausts && ExhaustUse::of(s, t, slot, obj_ability, a) == ExhaustUse::Again)
        {
            continue;
        }
        let (restricted, rider) = if let Some(restriction) = a.spend() {
            if !reads_restrictions {
                continue;
            }
            let Some(id) = t.restriction_id(restriction) else {
                continue;
            };
            let words = s.ability_words(t, slot, obj_ability);
            let made = remembered::Made::By(slot);
            if !paying.accepts(s, t, id, made, &words) {
                continue;
            }
            (true, paying.rides(s, t, id, &words))
        } else {
            (false, false)
        };
        let limit = s.activation_limit(t, obj_ability, a);
        // A cost that removes counters can be paid only while the source has that many (see
        // CR 118.3). Without {T}, it can be paid that often, so the ability is an extra of its
        // own that the payment may activate that many times.
        let counters = removed_counter(a)
            .map(|removed| counter_repeats(s, t, slot, (obj_ability, limit), removed));
        if counters == Some(0)
            || put_counter(a).is_some_and(|(kind, _)| {
                crate::continuous::rule_change::permanent_cant_get_counters(s, t, slot, kind)
            })
        {
            continue;
        }
        // One whose whole cost is mana is an extra of its own too, as often for each permanent of
        // the slot as its limit leaves: tapping the permanent for another ability leaves it (see CR 602.5b for its
        // limit), and so is one whose whole cost is life. One that takes life or energy, or has no
        // limit, is only in a game that says so.
        let (repeats, unlimited) = match repeat_count(
            s,
            t,
            player,
            slot,
            (obj_ability, limit, a),
            (paying, special, counters),
        ) {
            Some((0, _)) => continue,
            Some((n, unlimited)) => (Some(n), unlimited),
            None => (None, false),
        };
        if let Some(n) = repeats {
            let mut own = Vec::new();
            eval_activation(
                s,
                t,
                slot,
                obj_ability,
                a,
                changes,
                restricted,
                rider,
                firsts,
                Numbers::default(),
                &mut own,
            )?;
            if !own.is_empty() {
                has_restricted |= restricted;
                let count = u8::try_from(n).unwrap_or(u8::MAX);
                // An unlimited ability is the first of an artifact once, for a price of its own.
                if unlimited && own.iter().any(|a| a.first.is_first()) {
                    let (first, later) = own.into_iter().partition(|a| a.first.is_first());
                    push_repeated(s, slot, 1, false, first, extras)?;
                    own = later;
                }
                push_repeated(s, slot, count, unlimited, own, extras)?;
            }
            continue;
        }
        let numbers = if let Some(kind) = counted_removal(a) {
            let numbers = counted::numbers(s, slot, (a, kind));
            if !a.cost().does(CostAction::Tap) {
                // It leaves the source to be tapped for another ability, so it is an extra of its
                // own, activated once ([`counted_removal`] says why).
                let mut own = Vec::new();
                for number in numbers {
                    eval_activation(
                        s,
                        t,
                        slot,
                        obj_ability,
                        a,
                        changes,
                        restricted,
                        rider,
                        firsts,
                        Numbers { number, x: 0 },
                        &mut own,
                    )?;
                }
                if !own.is_empty() {
                    has_restricted |= restricted;
                    push_repeated(s, slot, 1, false, own, extras)?;
                }
                continue;
            }
            numbers
        } else {
            reveal::numbers(s, t, player, slot, (obj_ability, a), paying)
        };
        let before = activations.len();
        for number in numbers {
            for x in announced::in_payment(a, changes) {
                eval_activation(
                    s,
                    t,
                    slot,
                    obj_ability,
                    a,
                    changes,
                    restricted,
                    rider,
                    firsts,
                    Numbers { number, x },
                    activations,
                )?;
            }
        }
        has_restricted |= restricted && activations.len() != before;
    }
    if activations.is_empty() {
        return Ok(has_restricted);
    }
    has_restricted |= activations.iter().any(|a| a.total_reserved() > 0);
    // Of two abilities that make the same mana, a plan takes the first, so the one that takes
    // less life and energy goes first.
    if special && activations.iter().any(|a| !a.toll.is_none()) {
        vellum_kernel::sorting::by_key(activations, |a| a.toll);
    }
    let key = s.definition(slot).key();
    // Permanents of one card with the same activations are one extra, though an effect such as
    // Mana Flare or Urborg, Tomb of Yawgmoth changes what they make: the activations above
    // apply it, and each names the ability it activates, so one that lost or gained a mana
    // ability has different activations. A player may control more such lands than there is
    // room for extras.
    // A stack of identical tokens is one slot that stands for several permanents, each with
    // the abilities (see CR 111.4 on tokens): each counts, as a payment taps or sacrifices them
    // one at a time. A plan counts an extra's activations in a byte, so a stack of more than
    // 255 counts as 255, which never says it pays what it cannot.
    let copies = u8::try_from(s.multiplicity(slot)).unwrap_or(u8::MAX);
    if let Some(existing) = extras.iter_mut().find(|e| {
        !e.repeats
            && e.least == key
            && e.count.checked_add(copies).is_some()
            && e.activations == *activations
    }) {
        existing.members.insert(slot);
        existing.count += copies;
        return Ok(has_restricted);
    }
    if extras.len() >= max_extras::<L>() {
        return Err(Full::here());
    }
    let most = activations
        .iter()
        .map(RichActivation::total_mana)
        .max()
        .unwrap_or(0);
    extras.push(Extra {
        members: Bitboard::single(slot),
        count: copies,
        most,
        free: std::cell::OnceCell::new(),
        outcomes: std::cell::OnceCell::new(),
        least: key,
        activations: std::mem::take(activations),
        repeats: false,
        unlimited: false,
        bound: false,
        ordered: false,
    });
    Ok(has_restricted)
}

/// Whether the cost of the mana ability `a` is one of the forms that a payment plans, but for one
/// that reveals cards ([`reveal_mana`]).
fn has_planned_cost(a: &Ability) -> bool {
    is_consumed(a)
        || is_tap_for_mana(a)
        || is_tap_with_mana_price(a)
        || is_untap_with_mana_price(a)
        || is_bare_mana_price(a)
        || is_consumed_with_mana_price(a)
        || removed_counter(a).is_some()
        || put_counter(a).is_some()
        || counted_removal(a).is_some()
        || is_life_price(a)
        || is_energy_price(a)
        || is_exert_price(a)
}

/// The numbers a payment chooses as it plans an activation: how many cards the cost reveals or
/// counters it removes, and the X announced, each 0 for an ability that asks for none.
#[derive(Clone, Copy, Default)]
struct Numbers {
    number: u8,
    x: u8,
}

fn doubles_kind(term: &vellum_card::Term) -> Option<u8> {
    let Amount::UnspentManaOf(vellum_card::Players::You, color) = term.amount else {
        return None;
    };
    Some(
        if term.kinds == vellum_card::Kinds::Fixed(1 << color.index()) {
            1 << color.index()
        } else {
            0
        },
    )
}

fn is_counted_product(a: &Ability) -> bool {
    a.product().iter().any(|term| {
        !matches!(
            term.amount,
            Amount::Fixed(_) | Amount::X | Amount::UnspentManaOf(vellum_card::Players::You, _)
        )
    })
}

fn eval_term_kinds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    kinds: vellum_card::Kinds,
    words: &dyn Fn() -> crate::card::Words,
) -> u8 {
    match kinds {
        vellum_card::Kinds::CouldProduce(filter) => {
            changes::could_produce(s, t, s.controller(slot), filter, &words())
        }
        vellum_card::Kinds::ColorsCouldProduce(filter) => {
            changes::colors_could_produce(s, t, s.controller(slot), filter, &words())
        }
        kinds @ (vellum_card::Kinds::Fixed(_)
        | vellum_card::Kinds::ColorsOfExiledWithThis
        | vellum_card::Kinds::ColorsOfThis
        | vellum_card::Kinds::DeckColors
        | vellum_card::Kinds::PaidCouldProduce
        | vellum_card::Kinds::IfExiledWithThis(_)
        | vellum_card::Kinds::IfControlsColor(_)
        | vellum_card::Kinds::CommanderIdentity
        | vellum_card::Kinds::ColorsNotedInDraft(_)
        | vellum_card::Kinds::Chosen
        | vellum_card::Kinds::LastNoted
        | vellum_card::Kinds::LastNotedOf(_)
        | vellum_card::Kinds::Optional(_)
        | vellum_card::Kinds::ColorsOfMatchingInGraveyard(_)
        | vellum_card::Kinds::ColorsAmong(_)) => changes::own_kinds(s, t, slot, kinds, words),
        vellum_card::Kinds::DevotionColor | vellum_card::Kinds::DifferentColors => {
            unreachable!("read above")
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn eval_term_amount<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    a: &Ability,
    term: &vellum_card::Term,
    has_removal: bool,
    Numbers { number, x }: Numbers,
    words: &dyn Fn() -> crate::card::Words,
) -> Result<u64, Full> {
    if let vellum_card::Kinds::LastNotedOf(color) = term.kinds {
        Ok(s.noted_mana_of(slot, color))
    } else if let Amount::Fixed(n) = term.amount {
        Ok(u64::from(n))
    } else if has_removal {
        Ok(counted_term(term.amount, number.into()))
    } else if let Amount::X = term.amount {
        Ok(u64::from(x))
    } else if number > 0
        && let Some(per_card) = reveal_mana(a)
    {
        Ok(u64::from(per_card.each) * u64::from(number))
    } else {
        Ok(crate::interpret::counted_amount_through(s, t, slot, term.amount, words())?.to_u64())
    }
}

#[allow(clippy::too_many_arguments)]
fn eval_activation<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    obj_ability: ObjectAbility,
    a: &Ability,
    changes: &MatchingChanges<L::Slot>,
    restricted: bool,
    rider: bool,
    firsts: FirstPrices,
    Numbers { number, x }: Numbers,
    activations: &mut Vec<RichActivation<L::Mana>>,
) -> Result<(), Full> {
    if number == 0 && !has_planned_cost(a) {
        return Ok(());
    }
    let removal = counted_removal(a);
    let mut terms = [(0, 0, false); 8];
    let mut count = 0;
    let words = || s.ability_words(t, slot, obj_ability);
    let mut devotion = Vec::new();
    let mut different = Vec::new();
    let mut doubles_unspent = 0u8;
    for term in a.product() {
        if term.kinds == vellum_card::Kinds::DevotionColor {
            devotion = super::super::devotion::alternatives(s, t, slot)?;
            continue;
        }
        if let Some(kind) = doubles_kind(term) {
            doubles_unspent |= kind;
            continue;
        }
        let amount = eval_term_amount(
            s,
            t,
            slot,
            a,
            term,
            removal.is_some(),
            Numbers { number, x },
            &words,
        )?;
        if amount == 0 {
            continue;
        }
        if term.kinds == vellum_card::Kinds::DifferentColors {
            different = sets_of_colors(amount);
            continue;
        }
        let kinds = eval_term_kinds(s, t, slot, term.kinds, &words);
        if kinds != 0 {
            *terms.get_mut(count).ok_or(Full::here())? = (kinds, amount, term.uniform);
            count += 1;
        }
    }
    // An activation that makes no mana contributes no triggered additions (see CR 106.12a).
    if count == 0 && devotion.is_empty() && different.is_empty() && doubles_unspent == 0 {
        return Ok(());
    }
    let player = s.controller(slot);
    let prices = firsts.prices(s, t, slot, a.condition().is_some(), &|begins| {
        super::super::priority::mana_price(s, t, player, slot, obj_ability, a, x, begins)
    });
    // A price that mana of one color pays in several ways ([`SpendsToActivate::ways`]) is as many
    // activations. One of generic mana or plain symbols alone has no other way.
    let ways = |price: ManaCost| {
        let spends = if price.hybrid.is_empty() {
            SpendsToActivate::AsPrinted
        } else {
            spends_on_ability(s, t, player, slot, obj_ability)
        };
        spends.ways(price)
    };
    let (spare, fewer) = counted::among_numbers(s, slot, a, changes, number);
    let act = RichActivation {
        ability: Some(obj_ability),
        original_kind: 0,
        replacement: None,
        price: ManaCost::NONE,
        terms: [EvaluatedTerm::default(); 8],
        own_term_count: 0,
        term_count: 0,
        type_produced: L::Mana::ZERO,
        consumed: a.consumes_permanent(),
        untaps: a.cost().untaps(),
        restricted,
        reserved: [0; KINDS],
        colored: restricted
            && (a.spend()).is_some_and(|r| r.also == AlsoPays::EverythingButGeneric),
        rider,
        conditional: a.condition().is_some(),
        limited: a.limit().is_once(),
        exerts: a.cost().does(CostAction::Exert),
        exhaust: ExhaustUse::of(s, t, slot, obj_ability, a),
        first: FirstUse::None,
        removes: removal.map_or_else(|| removed_counter(a), |kind| Some((kind, number))),
        puts: put_counter(a),
        number,
        spare,
        fewer,
        x,
        counts_others: false,
        doubles_unspent,
        doubles_multiplier: 1,
        counted: number == 0 && removal.is_none() && is_counted_product(a),
        toll: Toll::of(s, t, slot, a),
        damage: 0,
    };
    let untapped;
    let changes = if a.cost().does(CostAction::Tap) {
        changes
    } else {
        untapped = if s.has_mana_changes() {
            changes::of_cost(s, t, (player, slot), false)?
        } else {
            MatchingChanges::default()
        };
        &untapped
    };
    for way in 0..devotion.len().max(different.len()).max(1) {
        let terms = match different.get(way) {
            Some(colors) => colors.as_slice(),
            None => devotion
                .get(way)
                .map_or(&terms[..count], std::slice::from_ref),
        };
        let base = changes.can_replace().then(|| {
            terms
                .iter()
                .fold((0u64, 0), |(total, kinds), &(bits, n, _)| {
                    (total.saturating_add(n), kinds | bits)
                })
        });
        let replaced = base.map(|base| changes.products(base));
        let plain = [Product {
            mana: None,
            multiplier: changes.multiplier,
            recolored: 0,
        }];
        let products = replaced.as_deref().unwrap_or(&plain);
        let prices = (prices.into_iter().flatten())
            .flat_map(|(price, first)| ways(price).map(move |price| (price, first)));
        for (price, first) in prices {
            let act = RichActivation {
                price,
                first,
                original_kind: devotion.get(way).map_or(0, |&(kind, ..)| kind),
                ..act
            };
            for &product in products {
                record_activation(act, terms, changes, base, product, activations)?;
            }
        }
    }
    Ok(())
}

/// How much mana `act` of the permanent in `slot` makes as the board is now: what
/// [`RichActivation::total_mana`] said when the payment was planned, unless the payment has
/// since changed what it counts.
pub(super) fn total_now<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    act: &RichActivation<L::Mana>,
) -> Result<u64, Full> {
    let Some((id, a)) = s
        .abilities(t, slot)
        .find(|&(id, _)| Some(id) == act.ability)
    else {
        return Ok(0);
    };
    let changes = if s.has_mana_changes() {
        changes::matching(s, t, (s.controller(slot), slot))?
    } else {
        MatchingChanges::default()
    };
    let mut now = Vec::new();
    eval_activation(
        s,
        t,
        slot,
        id,
        a,
        &changes,
        act.restricted,
        act.rider,
        FirstPrices::NONE,
        Numbers {
            number: act.number,
            x: act.x,
        },
        &mut now,
    )?;
    // Each color of a devotion term makes its own amount, so only the planned color's counts.
    let one_color = a
        .product()
        .iter()
        .any(|term| term.kinds == vellum_card::Kinds::DevotionColor);
    Ok(now
        .iter()
        .filter(|now| !one_color || now.terms[0].kinds == act.terms[0].kinds)
        .map(RichActivation::total_mana)
        .max()
        .unwrap_or(0))
}

/// Records one replacement outcome as an alternative activation of the same permanent.
fn record_activation<M: UnsignedNumber, S>(
    mut act: RichActivation<M>,
    terms: &[(u8, u64, bool)],
    changes: &MatchingChanges<S>,
    base: Option<(u64, u8)>,
    product: Product,
    activations: &mut Vec<RichActivation<M>>,
) -> Result<(), Full> {
    let replacement = product.mana.map(|mana| [mana.term()]);
    let terms = replacement.as_ref().map_or(terms, |term| &term[..]);
    let multiplier = product.multiplier;
    let mut count = 0;
    for &(kinds, amount, uniform) in terms {
        let kinds = product.own_kinds(kinds);
        let copies = if multiplier > 1 && !uniform && !kinds.is_power_of_two() {
            amount
        } else {
            1
        };
        let scaled = (amount / copies)
            .checked_mul(multiplier)
            .ok_or(Full::here())?;
        let term = EvaluatedTerm {
            kinds,
            amount: M::try_from_u64(scaled).ok_or(Full::here())?,
            uniform: uniform || (multiplier > 1 && !kinds.is_power_of_two()),
        };
        for _ in 0..copies {
            *act.terms.get_mut(count).ok_or(Full::here())? = term;
            count += 1;
        }
    }
    act.own_term_count = u8::try_from(count).expect("fits u8");
    if act.doubles_unspent != 0 {
        act.doubles_multiplier = multiplier;
    }
    act.damage = changes.damage;
    act.type_produced = M::try_from_u64(changes.type_produced).ok_or(Full::here())?;
    act.counts_others = changes.counts_others;
    // Mana that can't pay generic mana is counted apart, and what is added for the payment is not.
    if count > 0 && !act.colored {
        act.reserved = changes.reserved_kinds()?;
    }
    act.replacement = base.map(|base| (base, product));
    // No kind is added only for a tap that makes some of it, so every way to choose the kinds
    // makes the same: record the one activation where it is.
    // Folded, as comparing the arrays calls `memcmp` for every activation.
    let asked = changes
        .if_produced
        .iter()
        .chain(&changes.added_as.if_produced);
    if asked.fold(0, |any, n| any | n) == 0 {
        return super::additions::record(act, changes, changes.fixed, activations);
    }
    record_additions(act, changes, 0, changes.fixed, activations)
}
