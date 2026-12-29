//! The reference for payments that activate mana abilities in sequence: every order of the
//! mana abilities a player could activate, each paying its own price from a pool it simulates,
//! then the cost matched symbol by symbol as [`super::reference_pays`] matches it. It reads
//! each mana ability's cost and product off the cards ([`State::abilities`]) and shares no
//! code with the solver (`mana::rich`, `mana::sources`), so a disagreement between the two is
//! a bug in one of them.
//!
//! Implements: none. Checks the mana solver's sequences of mana abilities by brute force.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::bitboard::Bitboard;
#[cfg(test)]
use crate::card::Amount;
use crate::card::{AbilityKind, CostAction, CostPart, ManaCost};
use crate::continuous::{ability_cost::is_raised, rule_change::cant_untap};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{self, Reason, Sink};
use crate::state::{RuleKind, State, Zone};
use crate::table::{
    GameTable, MOST_X_IN_PAYMENT, announces_x, counted_removal, is_graveyard_mana, removed_counter,
};
use vellum_card::Types;

use super::{UNITS, controls, reference_pays, spendable};
use crate::mana::Paying;

mod changes;
pub(super) mod graveyard;
pub(super) mod life;
mod production;

use life::{deals_damage, energy_part, life_added, life_part, price_symbols};

pub(super) use changes::{
    ReferenceChanges, activation_on, changed_activation, first_is_to_come, intrinsic_activations,
    live_mana_changes,
};

/// The most mana abilities with a price a position may have for the brute force to try every
/// order of them: past it, the position is skipped and counted in [`SKIPPED`].
const MOST_PRICED: usize = 10;

/// How many positions [`reference_sequences`] skipped for having more than [`MOST_PRICED`]
/// mana abilities with a price. Only written: no game reads it, so it changes no outcome.
pub(crate) static SKIPPED: AtomicU64 = AtomicU64::new(0);

/// One mana ability a permanent may be tapped for: its price, the mana part of its cost, and
/// each `(unrestricted, restricted)` pair of units of mana it may make, one for each way of
/// choosing the kind of a term whose units are all one kind ([`crate::card::Term::uniform`]).
/// Unrestricted units may pay later prices or the cost; restricted units pay only the cost
/// (see CR 106.6). Each unit is the set of kinds it may be.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Activation {
    pub(crate) price: ManaCost,
    /// Its price as the first activated ability of an artifact this turn, where it is one of an
    /// artifact and the turn has had none.
    pub(crate) first: Option<ManaCost>,
    /// The life it takes, which only a player with that much pays (see CR 119.4).
    pub(crate) life: u8,
    /// The energy counters it takes, which only a player with that many pays (see CR 118.3).
    energy: u8,
    pub(crate) makes: Vec<(Vec<u8>, Vec<u8>)>,
    /// Where a priced source's amount counts ([`counting`]), which permanent this is of, and
    /// whether it sacrifices it.
    source: u8,
    sacrifices: bool,
    /// For a counted amount: how many fewer units it makes once each of these permanents is
    /// sacrificed.
    less: Vec<(u8, usize)>,
}

impl Activation {
    /// An unrestricted activation of `price` whose product is `terms`, each its kinds, how many
    /// units it makes and whether all its units are one kind.
    pub(crate) fn of(price: ManaCost, terms: &[(u8, u8, bool)]) -> Activation {
        Activation::of_split(price, terms, &[], false)
    }

    fn of_split(
        price: ManaCost,
        own_terms: &[(u8, u8, bool)],
        extra_terms: &[(u8, u8, bool)],
        restricted: bool,
    ) -> Activation {
        let mut makes = vec![(Vec::new(), Vec::new())];
        let mut push_terms = |terms: &[(u8, u8, bool)], to_restricted: bool| {
            for &(kinds, amount, uniform) in terms {
                // One unit can keep all its possible kinds, even beside a sacrifice
                // that makes more mana. Only two or more units need to agree on a kind.
                let choices: Vec<u8> = if uniform && amount > 1 {
                    (0..6)
                        .map(|k| 1u8 << k)
                        .filter(|k| kinds & k != 0)
                        .collect()
                } else {
                    vec![kinds]
                };
                makes = makes
                    .iter()
                    .flat_map(|(unres, res)| {
                        choices.iter().map(move |&kind| {
                            let (mut u, mut r) = (unres.clone(), res.clone());
                            let dst = if to_restricted { &mut r } else { &mut u };
                            dst.extend(std::iter::repeat_n(kind, usize::from(amount)));
                            (u, r)
                        })
                    })
                    .collect();
            }
        };
        push_terms(own_terms, restricted);
        push_terms(extra_terms, false);
        Activation {
            price,
            first: None,
            life: 0,
            energy: 0,
            makes,
            source: 0,
            sacrifices: false,
            less: Vec::new(),
        }
    }

    /// Whether the search must try it in every order: it takes mana, life or energy that
    /// another may need.
    fn is_priced(&self) -> bool {
        !self.price.is_zero() || self.life != 0 || self.energy != 0
    }

    /// A non-sacrificing tap can be followed immediately by a free self-sacrifice ability.
    /// Only the tap's price needs to be paid before the two abilities add their mana.
    fn include_free_sacrifices(&mut self, sacrifices: &[Self]) {
        let mut combined = Vec::new();
        for (tap_u, tap_r) in &self.makes {
            combined.extend(
                sacrifices
                    .iter()
                    .flat_map(|sacrifice| &sacrifice.makes)
                    .map(|(sacrifice_u, sacrifice_r)| {
                        (
                            [tap_u.as_slice(), sacrifice_u.as_slice()].concat(),
                            [tap_r.as_slice(), sacrifice_r.as_slice()].concat(),
                        )
                    }),
            );
        }
        self.makes.extend(combined);
    }
}

/// Whether `player` can pay `cost` (X announced) for no spell by activating some of their mana
/// abilities in some order, each paying its price from the mana then in their pool, and paying
/// the cost from what is left (see [CR 605.3a]): "A player may activate an activated mana
/// ability ... whenever they are casting a spell or activating an ability that requires a mana
/// payment". `None` where a mana ability is one this reference does not read yet (a cost part
/// besides {T}, sacrificing its source, removing a counter from it and paying life, or an amount that
/// counts), where added mana or multipliers exceed the reference's byte fields,
/// where the units outgrow [`UNITS`], or where more than [`MOST_PRICED`] mana abilities have a
/// price, which [`SKIPPED`] counts.
///
/// [CR 605.3a]: https://yawgatog.com/resources/magic-rules/#R6053a
pub fn reference_sequences<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost,
) -> Option<bool> {
    reference_sequences_with(s, t, player, cost, Paying::NOTHING, Bitboard::EMPTY, &[])
}

/// [`reference_sequences`] with the restriction context for `paying`: the restricted mana that
/// it accepts pays too, both the mana that remembers in the pool and the mana of a
/// source whose mana ability makes restricted mana (see [CR 106.6]): "Some spells or abilities
/// that produce mana restrict how that mana can be spent".
///
/// Leaves out the permanents in `exclude`. Units of `spare` can pay the cost: the creatures or
/// artifacts a spell with convoke or improvise taps, and what they pay, which they pay as the
/// total cost is paid, after the mana abilities are activated (see [CR 601.2h]): "The player
/// pays the total cost."
///
/// [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
/// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
pub(super) fn reference_sequences_with<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost,
    paying: Paying<L>,
    exclude: Bitboard<L::Slot>,
    spare: &[u8],
) -> Option<bool> {
    if super::limits_generic(t) {
        return None;
    }
    let whole = |cost| reference_sequences_with(s, t, player, cost, paying, exclude, spare);
    if let Some(costs) = super::halves(cost) {
        return super::either_pays(costs.map(whole));
    }
    let pool = super::outlets::pool_units(s, t, player, exclude)?;
    let mut spare = spare.to_vec();
    if paying.reads_restrictions(t) {
        for mana in s.player(player).remembered_mana() {
            if paying.accepts_held(s, t, mana) {
                spare.push(crate::card::ManaSet::one(mana.color).colors);
            }
        }
    }
    let permanents = activations(s, t, player, paying, exclude, cost)?;
    // The life a player pays for mana is theirs beside what the spell or ability still takes
    // (see CR 119.4): "their life total is greater than or equal to the amount of the payment."
    let life = vellum_kernel::Number::to_i64(s.player(player).life()) - i64::from(paying.owes());
    let energy = i64::try_from(crate::mana::toll::energy_of(s, t, player)).ok()?
        - i64::from(paying.owes_all().energy);
    sequences_pay_with(&pool, &permanents, cost, &spare, (life, energy))
}

/// The mana abilities each permanent `player` controls could activate now, read
/// from the abilities it has, with the intrinsic ones of its basic land types (see CR 305.6).
/// Restricted mana is left out unless `paying` accepts it (see CR 106.6), and so is a mana
/// ability activated only as an instant, which no payment activates, an exhaust mana ability
/// already activated ([`used_up`]), and every permanent in `exclude`.
///
/// See [CR 302.6](https://yawgatog.com/resources/magic-rules/#R3026): "A creature's activated
/// ability with the tap symbol or the untap symbol in its activation cost can't be activated
/// unless the creature has been under its controller's control continuously since their most
/// recent turn began."
#[allow(clippy::too_many_lines)]
fn activations<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    paying: Paying<L>,
    exclude: Bitboard<L::Slot>,
    needed: ManaCost,
) -> Option<Vec<Vec<Activation>>> {
    if super::limits::reuses(s, t, player) {
        return None;
    }
    let mut permanents = Vec::new();
    let counting = counting(s, t, player);
    let mut gone = Vec::new();
    let (mut any_sacrifice, mut conditional) = (false, false);
    let mut counted = Vec::new();
    let mut counts_others = false;
    for &slot in s.battlefield() {
        let (d, o) = (s.derived(slot), s.object(slot));
        if d.controller != player
            || exclude.contains(slot)
            || super::payment::mana_locked(s, t, player, slot)
        {
            continue;
        }
        if crate::continuous::rule_change::cant_be_sacrificed(s, t, slot) {
            return None;
        }
        let sick = crate::continuous::rule_change::too_new_to_tap(s, t, slot, d);
        let can_tap = !(o.is_tapped() || sick);
        // A {Q} is paid only by a tapped source (see CR 107.6).
        let can_untap = o.is_tapped() && !sick && !cant_untap(s, t, slot);
        let changes = if can_tap {
            live_mana_changes(s, t, slot)?
        } else {
            ReferenceChanges::default()
        };
        counts_others |= changes.counts_others;
        let intrinsic = if can_tap {
            s.intrinsic_mana(t, slot)
        } else {
            0
        };
        // An intrinsic ability that costs more is no plain source, and none is read here.
        if intrinsic != 0 && is_raised(s, t, player, slot, &vellum_card::INTRINSIC_MANA[0]) {
            return None;
        }
        let mut taps = intrinsic_activations(intrinsic, &changes)?;
        // The life that the permanent's own rule adds to each of its mana abilities.
        let added = life_added(s, t, slot);
        if added != 0 {
            if deals_damage(s, t, player) || !t.rules_of(RuleKind::PayLife).is_empty() {
                return None;
            }
            if !crate::game::life::pays_for_mana(s, t, player) {
                continue;
            }
            for tap in &mut taps {
                tap.life = added;
            }
        }
        // Tapping an artifact land for its type's mana is an ability of an artifact too, which
        // costs no mana as the first or later.
        if first_is_to_come(s, t, player) && d.types.intersects(Types::ARTIFACT) {
            for tap in &mut taps {
                tap.first = Some(ManaCost::NONE);
            }
        }
        let mut sacrifices = Vec::new();
        let mut options = Vec::new();
        let source = u8::try_from(permanents.len()).ok()?;
        for (ability, a) in s.abilities(t, slot) {
            let words = s.ability_words(t, slot, ability);
            if a.kind() != AbilityKind::Mana
                || a.is_effect_mana()
                || (a.cost().does(CostAction::Sacrifice)
                    && crate::continuous::rule_change::cant_sacrifice_to_pay(s, t, player, slot))
                || is_graveyard_mana(a)
                || (!can_tap && a.cost().does(CostAction::Tap))
                || (!can_untap && a.cost().untaps())
                || a.timing().needs_priority()
                || super::limits::used_up(s, t, slot, ability, a)
                || super::outlets::is_outlet(a)
                || !spendable(s, t, paying, slot, (ability, a))
                || !controls(s, t, player, slot, a, &words)
            {
                continue;
            }
            let cost = a.cost();
            let taps_source = cost.does(CostAction::Tap);
            let limited = s.activation_limit(t, ability, a) != crate::card::Limit::None;
            let sacrifices_source = a.consumes_permanent();
            any_sacrifice |= sacrifices_source;
            conditional |= a.condition().is_some() && d.types.intersects(Types::ARTIFACT);
            // One that removes as many as its controller says, without {T}, is a permanent of its
            // own too, activated for all its counters at once.
            if counted_removal(a).is_some() && !taps_source {
                permanents.push(vec![activation_on(s, t, slot, a, &changes, words, 0)?]);
                continue;
            }
            // A cost that removes counters can be paid only while the source has that many (see
            // CR 118.3), and without {T} as often as it has them, within a limit: each activation is a permanent of its
            // own here, used at most once.
            if let Some((kind, each)) = removed_counter(a) {
                let has = vellum_kernel::UnsignedNumber::to_u64(s.counters_of(slot, kind));
                let mut n = has / u64::from(each);
                if limited {
                    n = n.min(super::limits::left(s, t, slot, ability, a).into());
                }
                if n == 0 {
                    continue;
                }
                if !taps_source {
                    if n > UNITS as u64 {
                        return None;
                    }
                    let once = activation_on(s, t, slot, a, &changes, words, 0)?;
                    for _ in 0..n {
                        permanents.push(vec![once.clone()]);
                    }
                    continue;
                }
            }
            // One activation for each X the cost has a use for, of which a payment makes one.
            let most = u64::from(MOST_X_IN_PAYMENT).min(needed.total(0));
            // An effect that changes what it makes has more ways to than this search holds.
            if announces_x(a) && changes != ReferenceChanges::default() {
                return None;
            }
            let xs = if announces_x(a) {
                1..=u8::try_from(most).ok()?
            } else {
                0..=0
            };
            for x in xs {
                let mut activation = activation_on(s, t, slot, a, &changes, words, x)?;
                if counting {
                    activation.source = source;
                    activation.sacrifices = sacrifices_source;
                    if sacrifices_source && x <= 1 {
                        gone.push((source, slot));
                    }
                    for term in a.product() {
                        if !matches!(
                            term.amount,
                            vellum_card::Amount::Fixed(_) | vellum_card::Amount::X
                        ) && counted_removal(a).is_none()
                        {
                            counted.push((source, slot, ability, term.amount));
                        }
                    }
                }
                activation.life = life_part(cost) + added;
                activation.energy = energy_part(cost);
                if activation.life != 0 {
                    // A mana ability that damages its controller takes life this search does not
                    // count, and a payment that exiles cards instead takes none.
                    if deals_damage(s, t, player) || !t.rules_of(RuleKind::PayLife).is_empty() {
                        return None;
                    }
                    if !crate::game::life::pays_for_mana(s, t, player) {
                        continue;
                    }
                }
                let bare = cost.parts().iter().all(|p| matches!(p, CostPart::Life(_)));
                // A cost of mana, life or both with no limit may be paid any number of times. Each
                // is a permanent of its own here: as many as the player's life allows for one that
                // costs life alone, and otherwise one for each symbol, or generic mana, of the cost
                // and each symbol of a price another ability asks once, as the others' mana could
                // have paid what its own does.
                if bare && !limited {
                    let uses = if cost.mana.is_zero() {
                        let life = vellum_kernel::Number::to_i64(s.player(player).life());
                        life.max(0).unsigned_abs() / u64::from(activation.life.max(1))
                    } else {
                        // The first of an artifact may cost less, so one more may be of use.
                        needed.total(0)
                            + price_symbols(s, t, player)
                            + u64::from(activation.first.is_some())
                    };
                    let uses = usize::try_from(uses).ok()?;
                    if uses > UNITS {
                        return None;
                    }
                    permanents.extend(std::iter::repeat_n(vec![activation], uses));
                    continue;
                }
                // A cost of mana alone leaves the permanent's other abilities: another permanent
                // here, as often as its limit says (see CR 602.5b).
                if bare {
                    let left = super::limits::left(s, t, slot, ability, a);
                    let copies = s.multiplicity(slot) * u64::from(left);
                    if copies > UNITS as u64 {
                        return None;
                    }
                    for _ in 0..copies {
                        permanents.push(vec![activation.clone()]);
                    }
                    continue;
                }
                if taps_source && !sacrifices_source {
                    taps.push(activation);
                } else if matches!(cost.parts(), [CostPart::This(_)])
                    && sacrifices_source
                    && !activation.is_priced()
                {
                    sacrifices.push(activation);
                } else {
                    options.push(activation);
                }
            }
        }
        // Sacrifice moves the permanent away (see CR 701.21a: "To sacrifice a permanent, its
        // controller moves it from the battlefield directly to its owner's graveyard."). A tap
        // ability can go first if it leaves the permanent available for the sacrifice.
        if counting && !sacrifices.is_empty() && !taps.is_empty() {
            // The sacrifice may wait until a source has counted its creature, so it is a
            // choice of its own, after which the permanent taps no more.
            permanents.push(std::mem::take(&mut sacrifices));
        }
        if !sacrifices.is_empty() {
            for tap in &mut taps {
                tap.include_free_sacrifices(&sacrifices);
            }
        }
        options.extend(taps);
        options.extend(sacrifices);
        // A stack of identical tokens is one permanent that stands for several, each with the
        // abilities (see CR 111.4 on tokens, and see CR 605.3a on activating each one). A stack
        // past the units the search holds gives up, as `sequences_pay_with` does for any other
        // excess.
        if !options.is_empty() {
            let copies = s.multiplicity(slot);
            if copies > UNITS as u64 {
                return None;
            }
            for _ in 1..copies {
                // Each is a source of its own: sacrificing one leaves the others.
                let copy = u8::try_from(permanents.len() + 1).ok()?;
                let mut each = options.clone();
                if counting {
                    for activation in &mut each {
                        activation.source = copy;
                    }
                    if gone.iter().any(|&(of, _)| of == source) {
                        gone.push((copy, slot));
                    }
                    let same: Vec<_> = (counted.iter())
                        .filter(|&&(of, ..)| of == source)
                        .map(|&(_, slot, ability, amount)| (copy, slot, ability, amount))
                        .collect();
                    counted.extend(same);
                }
                permanents.push(each);
            }
            permanents.push(options);
        }
    }
    let exclude = exclude | paying.spared(s, player);
    permanents.extend(graveyard::activations(s, t, player, exclude));
    permanents.extend(life::paid_for_mana(s, t, player, paying)?);
    // What each tap adds then depends on what was sacrificed before it, which is not enumerated.
    if counts_others && any_sacrifice {
        return None;
    }
    for (source, slot, ability, amount) in counted {
        let less = without_each(s, t, slot, ability, amount, &gone)?;
        for activation in permanents.iter_mut().flatten() {
            if activation.source == source && activation.is_priced() {
                activation.less.clone_from(&less);
            }
        }
    }
    // An ability of an artifact that is being paid for has begun, and is the first.
    if paying.begins_artifact {
        for activation in permanents.iter_mut().flatten() {
            activation.first = None;
        }
    }
    // Each condition is read as the board stands, so this can't say that a sacrifice made for the
    // first ability of an artifact stops a later one.
    let costs_less = |a: &Activation| a.first.is_some_and(|first| first != a.price);
    if any_sacrifice && conditional && permanents.iter().flatten().any(costs_less) {
        return None;
    }
    Some(permanents)
}

/// Whether a mana ability of a permanent `player` controls has a price and makes an amount
/// counted from the game, so that a permanent sacrificed to pay that price is no longer counted.
fn counting<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    s.battlefield().iter().any(|&slot| {
        s.derived(slot).controller == player
            && s.abilities(t, slot).any(|(_, a)| {
                a.kind() == AbilityKind::Mana
                    && !a.cost().mana.is_zero()
                    && counted_removal(a).is_none()
                    && (a.product().iter()).any(|term| {
                        !matches!(
                            term.amount,
                            vellum_card::Amount::Fixed(_) | vellum_card::Amount::X
                        )
                    })
            })
    })
}

/// How many fewer `amount` counts for the ability `ability` of the permanent in `slot` once
/// each permanent of `sacrificed` alone has left the battlefield.
fn without_each<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: crate::card::ObjectAbility,
    amount: vellum_card::Amount,
    sacrificed: &[(u8, L::Slot)],
) -> Option<Vec<(u8, usize)>> {
    let count = |s: &State<L>| {
        let words = s.ability_words(t, slot, ability);
        crate::interpret::amount_through(s, t, slot, amount, Some(words)).ok()
    };
    let now = count(s)?;
    let mut less: Vec<(u8, usize)> = Vec::new();
    for &(source, gone) in sacrificed {
        if gone == slot || less.iter().any(|&(of, _)| of == source) {
            continue;
        }
        let mut after = s.clone();
        let sink = &mut Sink::off();
        event::move_one(
            &mut after,
            t,
            sink,
            gone,
            Zone::Graveyard,
            Reason::Sacrifice,
        )
        .ok()?;
        crate::continuous::layers::refresh(&mut after, t, sink).ok()?;
        let fewer = usize::from(now.saturating_sub(count(&after)?));
        less.push((source, fewer));
    }
    Some(less)
}

#[cfg(test)]
fn activation(a: &crate::card::Ability) -> Option<Activation> {
    let tap_only = a.cost().does(CostAction::Tap)
        && a.cost().parts().iter().all(|part| {
            matches!(
                part,
                CostPart::This(CostAction::Tap | CostAction::Sacrifice)
            )
        });
    if !tap_only {
        return None;
    }
    let mut terms = Vec::new();
    for term in a.product() {
        let (vellum_card::Kinds::Fixed(bits), Amount::Fixed(n)) = (term.kinds, term.amount) else {
            return None;
        };
        terms.push((bits, n, term.uniform));
    }
    Some(Activation::of(a.cost().mana, &terms))
}

/// Whether `cost` can be paid from the units of `pool` and those that the permanents'
/// activation options make, one option per permanent. The search tries every order and every
/// way of paying each option's price from the units then in the pool. `None` as
/// [`reference_sequences`] says.
#[cfg(test)]
fn sequences_pay(pool: &[u8], permanents: &[Vec<Activation>], cost: ManaCost) -> Option<bool> {
    sequences_pay_with(pool, permanents, cost, &[], (20, 0))
}

/// [`sequences_pay`] with the units of `spare` beside, which pay the cost and never a price, by
/// a player with this much life and energy to pay.
fn sequences_pay_with(
    pool: &[u8],
    permanents: &[Vec<Activation>],
    cost: ManaCost,
    spare: &[u8],
    have: (i64, i64),
) -> Option<bool> {
    let priced = permanents
        .iter()
        .flatten()
        .filter(|a| a.is_priced())
        .count();
    // Where the first ability of an artifact costs less than the later ones, so is each artifact.
    let firsts = (permanents.iter().flatten()).any(|a| a.first.is_some_and(|p| p != a.price));
    // A permanent that sacrifices where an amount is counted is tried in every order too.
    let ordered = |options: &&Vec<Activation>| {
        (options.iter()).any(|a| a.is_priced() || a.sacrifices || (firsts && a.first.is_some()))
    };
    let most = if firsts { 10 } else { 16 };
    if priced > MOST_PRICED || permanents.iter().filter(ordered).count() > most {
        SKIPPED.fetch_add(1, Ordering::Relaxed);
        return None;
    }
    // A permanent with no priced activation is tapped first, for one of them: more mana never
    // makes a cost unpayable, and what it makes may pay a price. Where each of its
    // activations makes one unit, that is one unit of any of their kinds. Each start is kept
    // once, sorted: under Mana Flare each land of two colors makes two units of either, and
    // a list of every order would double with each such land.
    let (flexible, plain): (Vec<_>, Vec<_>) = permanents.iter().partition(ordered);
    // Every start holds the pool, the spare units and at least the fewest units each plain
    // permanent makes. Past `UNITS`, `search` answers `None` from every start, so answer it
    // here, before the starts are listed: with a hundred lands of two ways each, the list
    // would take minutes to build and none of it would be searched.
    let fewest: usize = plain
        .iter()
        .map(|options| {
            options
                .iter()
                .flat_map(|a| &a.makes)
                .map(|(u, r)| u.len() + r.len())
                .min()
                .unwrap_or(0)
        })
        .sum();
    if pool.len() + spare.len() + fewest > UNITS {
        return None;
    }
    let mut init_spare = spare.to_vec();
    vellum_kernel::sorting::sort(&mut init_spare);
    let mut starts: BTreeSet<(Vec<u8>, Vec<u8>)> = BTreeSet::from([(pool.to_vec(), init_spare)]);
    for options in plain {
        let makes: Vec<&(Vec<u8>, Vec<u8>)> = options.iter().flat_map(|a| &a.makes).collect();
        let one_unres = makes.iter().all(|(u, r)| u.len() == 1 && r.is_empty());
        let ways: Vec<(Vec<u8>, Vec<u8>)> = if one_unres {
            vec![(
                vec![makes.iter().fold(0, |kinds, (u, _)| kinds | u[0])],
                Vec::new(),
            )]
        } else {
            makes.into_iter().cloned().collect()
        };
        if starts.len().saturating_mul(ways.len()) > 1024 {
            SKIPPED.fetch_add(1, Ordering::Relaxed);
            return None;
        }
        starts = starts
            .iter()
            .flat_map(|(start_u, start_r)| {
                ways.iter().map(move |(made_u, made_r)| {
                    let (mut u, mut r) = (start_u.clone(), start_r.clone());
                    u.extend(made_u);
                    vellum_kernel::sorting::sort(&mut u);
                    r.extend(made_r);
                    vellum_kernel::sorting::sort(&mut r);
                    (u, r)
                })
            })
            .collect();
    }
    let flexible: Vec<&Vec<Activation>> = flexible.into_iter().collect();
    let mut seen = BTreeSet::new();
    let mut unknown = false;
    for (start_u, start_r) in starts {
        match search(
            start_u,
            (0, 0, true),
            &flexible,
            cost,
            &start_r,
            have,
            &mut seen,
        ) {
            Some(true) => return Some(true),
            Some(false) => {}
            None => unknown = true,
        }
    }
    (!unknown).then_some(false)
}

/// The tapped permanents and sacrificed sources, life and energy left, pool and spare units of a
/// position tried, and whether no ability of an artifact was activated yet.
type Position = ((u16, u128, bool), (i64, i64), Vec<u8>, Vec<u8>);

/// [`sequences_pay`] from `pool` once the permanents in `used`, a bit per place in `flexible`,
/// were tapped, and those in `gone`, a bit per source, sacrificed: whether the cost is paid now, with the units of `spare` beside, or after
/// tapping one more. `open` is whether no ability of an artifact was activated yet. `seen` holds the positions already tried.
#[allow(clippy::too_many_arguments)]
fn search(
    mut pool: Vec<u8>,
    (used, gone, open): (u16, u128, bool),
    flexible: &[&Vec<Activation>],
    cost: ManaCost,
    spare: &[u8],
    (life, energy): (i64, i64),
    seen: &mut BTreeSet<Position>,
) -> Option<bool> {
    if pool.len() + spare.len() > UNITS {
        return None;
    }
    let paid = if spare.is_empty() {
        reference_pays(&pool, cost)
    } else {
        reference_pays(&[pool.as_slice(), spare].concat(), cost)
    };
    if paid {
        return Some(true);
    }
    vellum_kernel::sorting::sort(&mut pool);
    let mut sorted_spare = spare.to_vec();
    vellum_kernel::sorting::sort(&mut sorted_spare);
    if !seen.insert((
        (used, gone, open),
        (life, energy),
        pool.clone(),
        sorted_spare,
    )) {
        return Some(false);
    }
    let mut unknown = false;
    for (i, options) in flexible.iter().enumerate() {
        if used & (1 << i) != 0 {
            continue;
        }
        for activation in *options {
            let source = 1u128.checked_shl(activation.source.into())?;
            if gone & source != 0 {
                continue;
            }
            let gone = if activation.sacrifices {
                gone | source
            } else {
                gone
            };
            let less: usize = (activation.less.iter())
                .filter(|&&(of, _)| gone & (1 << of) != 0)
                .map(|&(_, n)| n)
                .sum();
            let life_left = life - i64::from(activation.life);
            let energy_left = energy - i64::from(activation.energy);
            if activation.life != 0 && life_left < 0 || activation.energy != 0 && energy_left < 0 {
                continue;
            }
            let price = (activation.first)
                .filter(|_| open)
                .unwrap_or(activation.price);
            let open = open && activation.first.is_none();
            for left in payments(&pool, price) {
                for (made_u, made_r) in &activation.makes {
                    let mut next = left.clone();
                    next.extend(&made_u[..made_u.len().saturating_sub(less)]);
                    let mut next_spare = spare.to_vec();
                    next_spare.extend(made_r);
                    let next_used = (used | (1 << i), gone, open);
                    match search(
                        next,
                        next_used,
                        flexible,
                        cost,
                        &next_spare,
                        (life_left, energy_left),
                        seen,
                    ) {
                        Some(true) => return Some(true),
                        Some(false) => {}
                        None => unknown = true,
                    }
                }
            }
        }
    }
    (!unknown).then_some(false)
}

/// What is left of `pool`, a sorted list of units, after each way of paying `price` from it:
/// every choice of as many units as the price takes that pays it, each choice of how many units
/// of each set of kinds once.
pub(super) fn payments(pool: &[u8], price: ManaCost) -> Vec<Vec<u8>> {
    let total = usize::try_from(price.total(0)).expect("a price fits a usize");
    if total == 0 {
        return vec![pool.to_vec()];
    }
    let mut kinds: Vec<(u8, usize)> = Vec::new();
    for &unit in pool {
        match kinds.last_mut() {
            Some((last, n)) if *last == unit => *n += 1,
            _ => kinds.push((unit, 1)),
        }
    }
    let mut out = Vec::new();
    let mut counts = vec![0; kinds.len()];
    choose(&kinds, 0, total, &mut counts, &mut |counts| {
        let spent: Vec<u8> = (kinds.iter().zip(counts))
            .flat_map(|(&(unit, _), &n)| std::iter::repeat_n(unit, n))
            .collect();
        if reference_pays(&spent, price) {
            let left = (kinds.iter().zip(counts))
                .flat_map(|(&(unit, have), &n)| std::iter::repeat_n(unit, have - n))
                .collect();
            out.push(left);
        }
    });
    out
}

/// Calls `each` with every way of taking `left` units from the sets of kinds of `kinds` from
/// the one at `at` on, as a count for each set.
fn choose(
    kinds: &[(u8, usize)],
    at: usize,
    left: usize,
    counts: &mut Vec<usize>,
    each: &mut dyn FnMut(&[usize]),
) {
    if at == kinds.len() {
        if left == 0 {
            each(counts);
        }
        return;
    }
    for n in 0..=left.min(kinds[at].1) {
        counts[at] = n;
        choose(kinds, at + 1, left - n, counts, each);
    }
    counts[at] = 0;
}

#[cfg(test)]
mod tests;
