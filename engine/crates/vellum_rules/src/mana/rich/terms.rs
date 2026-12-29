//! Evaluated terms and concrete outcome enumeration for `mana::rich`.
//!
//! Implements: none. Enumerates mana assignments for rich mana abilities.

use vellum_card::{AlsoPays, CounterKind};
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
use super::super::changes::{self, MatchingChanges, Product};
use super::super::firsts::{FirstPrices, FirstUse};
use super::super::limits::ExhaustUse;
use super::super::remembered::{self, Paying};
use super::super::sources::{allowed, can_tap, may_be_sacrificed_for_mana, may_sacrifice_for_mana};
use super::super::toll::Toll;
use super::super::{KINDS, max_extras};
use super::super::{counted, reveal};
use super::additions::{record_additions, sets_of_colors};
use super::assign::{assign_each_of, assign_term_units, assign_terms};
use super::repeats::{counter_repeats, life_or_unlimited, push_repeated};
use super::{Extra, RichSupply};
use crate::continuous::ability_cost::mana_life_added;
use crate::continuous::rule_change::{SpendsToActivate, spends_on_ability};

/// One evaluated term of a mana ability's product: `amount` units of mana of `kinds`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(in crate::mana) struct EvaluatedTerm<M> {
    pub(in crate::mana) kinds: u8,
    pub(in crate::mana) amount: M,
    pub(in crate::mana) uniform: bool,
}

/// One mana ability on an [`super::Extra`] permanent, with its terms evaluated for the board now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(clippy::struct_excessive_bools)] // Each is one independent fact about the activation.
pub(in crate::mana) struct RichActivation<M> {
    /// `None` for the intrinsic mana ability of a basic land type (see CR 305.6).
    pub(super) ability: Option<ObjectAbility>,
    /// The original kind of an intrinsic ability, even when its output changes.
    pub(super) intrinsic: u8,
    /// The original amount and the selected result when threshold replacements are live.
    pub(super) replacement: Option<(u64, Product)>,
    pub(in crate::mana) price: ManaCost,
    pub(super) terms: [EvaluatedTerm<M>; 8],
    /// Leading terms produced by the tapped ability itself (`terms[..own_term_count]`);
    /// fixed additions from [`vellum_card::Added::Of`] follow in `terms[own_term_count..term_count]`.
    pub(super) own_term_count: u8,
    pub(super) term_count: u8,
    /// Count of [`vellum_card::Added::TypeProduced`] triggers matching this tap.
    pub(super) type_produced: M,
    pub(in crate::mana) consumed: bool,
    /// Whether the ability's cost includes the untap symbol (`{Q}`, see CR 107.6).
    pub(in crate::mana) untaps: bool,
    /// Whether the ability's own mana is restricted (see CR 106.6): its `own_terms` pay only
    /// the cost, while `extra_terms` and `type_produced` from mana-changing triggers are
    /// unrestricted.
    pub(super) restricted: bool,
    /// Whether that mana can't pay generic mana ([`super::super::colored`]).
    pub(in crate::mana) colored: bool,
    /// Whether the ability's restriction attaches a rider to the spell it pays for.
    pub(super) rider: bool,
    /// Whether the ability has a condition ("Activate only if ..."), read as the board stood
    /// before the payment, so the payment activates it before it sacrifices anything.
    pub(super) conditional: bool,
    /// Whether the ability can be activated only once (exhaust), so a payment spends it only
    /// where no other plan pays ([`super::spends_limited`]).
    pub(super) limited: bool,
    /// Whether its cost exerts its source, which then stays tapped (see CR 701.43a), so a payment
    /// makes it only where another plan costs more or gives the spell less
    /// ([`super::exerts`]).
    pub(super) exerts: bool,
    /// Whether it is an exhaust ability, activated before or not: the order of those matters
    /// ([`super::unlimited::Budget::exhausting`]).
    pub(super) exhaust: ExhaustUse,
    /// Whether its price is that of the first ability of an artifact this turn ([`super::super::firsts`]).
    pub(super) first: FirstUse,
    /// The counters its cost removes from its source ([`removed_counter`]).
    pub(super) removes: Option<(CounterKind, u8)>,
    /// The counters its cost puts on its source ([`put_counter`]).
    pub(super) puts: Option<(CounterKind, u8)>,
    /// Whether an amount it makes is counted from the game, as "for each creature you control"
    /// is, so sacrificing a permanent before it can change it ([`super::recount`]).
    pub(super) counted: bool,
    /// Whether what is added to its mana counts permanents ([`MatchingChanges::counts_others`]).
    /// Those may sacrifice themselves for mana too, so the order matters even with no price to pay.
    pub(super) counts_others: bool,
    /// How many cards of its controller's hand its cost reveals ([`super::super::reveal`]), or
    /// how many counters it removes from its source, where its controller says how many
    /// ([`super::super::counted`]).
    pub(super) number: u8,
    /// The mana that removing one counter fewer would leave out, where its controller says how
    /// many and fewer still make mana: 0 for any other. A plan that leaves that much unspent
    /// removes more than it needs ([`super::prune::removes_too_many`]).
    pub(super) spare: u64,
    /// Whether the source has another activation that removes more counters, and so makes more
    /// of the same mana for the same price: whether a cost is payable asks only that one.
    pub(super) fewer: bool,
    /// The X announced for it, which its price and its terms count ([`super::super::announced`]).
    pub(super) x: u8,
    /// The life and energy its cost takes.
    pub(in crate::mana) toll: Toll,
    /// The damage its source deals the payer once other effects' mana is added
    /// ([`MatchingChanges::damage`]), which is no cost.
    pub(super) damage: u16,
}

impl<M: UnsignedNumber> RichActivation<M> {
    pub(super) fn terms(&self) -> &[EvaluatedTerm<M>] {
        &self.terms[..usize::from(self.term_count)]
    }

    /// Whether it makes mana that can't pay generic mana, and costs no mana, life or energy.
    pub(in crate::mana) fn is_free_colored(&self) -> bool {
        self.colored && !self.fewer && self.price.is_zero() && self.takes().is_none()
    }

    pub(super) fn own_terms(&self) -> &[EvaluatedTerm<M>] {
        &self.terms[..usize::from(self.own_term_count)]
    }

    pub(super) fn extra_terms(&self) -> &[EvaluatedTerm<M>] {
        &self.terms[usize::from(self.own_term_count)..usize::from(self.term_count)]
    }

    pub(in crate::mana) fn total_mana(&self) -> u64 {
        self.terms()
            .iter()
            .fold(0u64, |acc, t| acc.saturating_add(t.amount.to_u64()))
            .saturating_add(self.type_produced.to_u64())
    }

    /// Calls `f` with each concrete color assignment this activation can produce. A false
    /// result stops enumeration, while an assignment that exceeds the layout returns `Full`.
    fn each_made(&self, f: &mut dyn FnMut([M; KINDS]) -> Result<bool, Full>) -> Result<bool, Full> {
        let mut made = [M::ZERO; KINDS];
        if self.type_produced.is_zero() {
            return assign_terms(self.terms(), 0, &mut made, f);
        }
        assign_terms(self.own_terms(), 0, &mut made, &mut |own| {
            self.each_added(own, own, f)
        })
    }

    /// Calls `f` with each (unrestricted, restricted) concrete color assignment. The ability's
    /// own terms are restricted when `self.restricted`; triggered mana is unrestricted.
    pub(in crate::mana) fn each_made_split(
        &self,
        f: &mut dyn FnMut([M; KINDS], [M; KINDS]) -> Result<bool, Full>,
    ) -> Result<bool, Full> {
        if !self.restricted {
            return self.each_made(&mut |made| f(made, [M::ZERO; KINDS]));
        }
        let mut made = [M::ZERO; KINDS];
        assign_terms(self.own_terms(), 0, &mut made, &mut |own| {
            self.each_added(own, [M::ZERO; KINDS], &mut |added| f(added, own))
        })
    }

    /// Adds triggered bonus mana (fixed and any-color) and then assigns each bonus unit of a type
    /// the ability produced.
    fn each_added(
        &self,
        own: [M; KINDS],
        mut made: [M; KINDS],
        f: &mut dyn FnMut([M; KINDS]) -> Result<bool, Full>,
    ) -> Result<bool, Full> {
        let mut produced = 0;
        for (k, n) in own.into_iter().enumerate() {
            if !n.is_zero() {
                produced |= 1 << k;
            }
        }
        assign_terms(self.extra_terms(), 0, &mut made, &mut |mut m| {
            if produced == 0 || self.type_produced.is_zero() {
                return f(m);
            }
            assign_each_of(produced, 0, self.type_produced, &mut m, &mut |m| f(*m))
        })
    }

    /// Calls `f` with each (unrestricted, restricted) pair of mana supplies. An unrestricted
    /// ability without a type-produced trigger needs concrete colors only for uniform terms.
    pub(super) fn each_units_split(
        &self,
        base: &RichSupply,
        restricted: &RichSupply,
        f: &mut dyn FnMut(RichSupply, RichSupply) -> Result<bool, Full>,
    ) -> Result<bool, Full> {
        if !self.restricted && self.type_produced.is_zero() {
            // Assigning every term that can make a kind to that kind gives its maximum.
            let mut most = [M::ZERO; KINDS];
            for term in self.terms() {
                for (k, n) in most.iter_mut().enumerate() {
                    if term.kinds & (1 << k) != 0 {
                        *n = n.checked_add(term.amount).ok_or(Full::here())?;
                    }
                }
            }
            return assign_term_units(self.terms(), 0, *base, &mut |u| f(u, *restricted));
        }
        self.each_made_split(&mut |unres, res| {
            let mut u = *base;
            let mut r = *restricted;
            for (k, (nu, nr)) in unres.into_iter().zip(res).enumerate() {
                if !nu.is_zero() {
                    u.add(1 << k, nu.to_i64());
                }
                if !nr.is_zero() {
                    r.add(1 << k, nr.to_i64());
                }
            }
            f(u, r)
        })
    }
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
/// Returns whether any activation makes restricted mana.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub(in crate::mana) fn collect_extra<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    d: &Derived<L>,
    paying: Paying<L>,
    firsts: FirstPrices,
    changes: Option<Result<MatchingChanges<L::Slot>, Full>>,
    extras: &mut Vec<Extra<L>>,
    activations: &mut Vec<RichActivation<L::Mana>>,
) -> Result<bool, Full> {
    let can_tap = can_tap(s, t, player, slot, d);
    // Most tapped permanents have no mana ability without {T}, and none of theirs is read.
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
    let changes = match changes {
        _ if !can_tap => MatchingChanges::default(),
        Some(changes) => changes?,
        None if s.has_mana_changes() => changes::matching(s, t, slot)?,
        None => MatchingChanges::default(),
    };
    activations.clear();
    // The life a static ability adds to the cost of each (see CR 601.2f), which the player must
    // have (see CR 119.4).
    let life_added = u16::from(mana_life_added(s, t, slot));
    let has_life = life_added == 0 || paying.life_for_mana(s, t, player) >= life_added.into();
    let intrinsic = if can_tap && has_life {
        s.intrinsic_mana(t, slot)
    } else {
        0
    };
    let intrinsic_products = if intrinsic != 0 && changes.can_replace() {
        changes.products(1)
    } else {
        Vec::new()
    };
    let plain_product = Product {
        mana: None,
        multiplier: changes.multiplier,
    };
    for k in (0..KINDS).filter(|k| intrinsic & (1 << k) != 0) {
        let act = RichActivation {
            ability: None,
            intrinsic: 1 << k,
            replacement: None,
            price: ManaCost::NONE,
            terms: [EvaluatedTerm::default(); 8],
            own_term_count: 0,
            term_count: 0,
            type_produced: L::Mana::ZERO,
            consumed: false,
            untaps: false,
            restricted: false,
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
            (intrinsic_products.as_slice(), Some(1))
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
                record_activation(act, &own, &changes, base, product, activations)?;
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
            if !paying.accepts(s, t, id, remembered::chosen_type(s, slot), &words) {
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
        let mut unlimited = false;
        let repeats =
            if special && let Some(n) = life_or_unlimited(s, t, player, slot, paying, a, limit) {
                if n == 0 {
                    continue;
                }
                unlimited = true;
                Some(n)
            } else if limit != Limit::None && pays_beside_tap(a) {
                let left = super::super::limits::uses_left(s, t, slot, obj_ability, limit);
                Some(s.multiplicity(slot).saturating_mul(left))
            } else {
                counters.filter(|_| !a.cost().does(CostAction::Tap))
            };
        if let Some(n) = repeats {
            let mut own = Vec::new();
            eval_activation(
                s,
                t,
                slot,
                obj_ability,
                a,
                &changes,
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
                        &changes,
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
            for x in announced::in_payment(a, &changes) {
                eval_activation(
                    s,
                    t,
                    slot,
                    obj_ability,
                    a,
                    &changes,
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

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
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
    // The one color of a devotion term is a way of activating apart, each with its amount.
    let mut devotion = Vec::new();
    // So is each set of colors of a term of different colors, a mana of each.
    let mut different = Vec::new();
    for term in a.product() {
        if term.kinds == vellum_card::Kinds::DevotionColor {
            devotion = super::super::devotion::alternatives(s, t, slot)?;
            continue;
        }
        let amount = if let Amount::Fixed(n) = term.amount {
            u64::from(n)
        } else if removal.is_some() {
            counted_term(term.amount, number.into())
        } else if let Amount::X = term.amount {
            u64::from(x)
        } else if let Amount::UnspentManaOf(..) = term.amount {
            // The plan would count the pool before this ability's price leaves it, so the
            // solver never activates it: its controller does, at priority (see CR 605.3a).
            0
        } else if number > 0
            && let Some(per_card) = reveal_mana(a)
        {
            u64::from(per_card.each) * u64::from(number)
        } else {
            crate::interpret::counted_amount_through(s, t, slot, term.amount, words())?.to_u64()
        };
        if amount == 0 {
            continue;
        }
        if term.kinds == vellum_card::Kinds::DifferentColors {
            different = sets_of_colors(amount);
            continue;
        }
        let kinds = match term.kinds {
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
            | vellum_card::Kinds::IfExiledWithThis(_)
            | vellum_card::Kinds::IfControlsColor(_)
            | vellum_card::Kinds::CommanderIdentity
            | vellum_card::Kinds::Chosen
            | vellum_card::Kinds::LastNoted
            | vellum_card::Kinds::ColorsOfMatchingInGraveyard(_)
            | vellum_card::Kinds::ColorsAmong(_)) => changes::own_kinds(s, t, slot, kinds, &words),
            vellum_card::Kinds::DevotionColor | vellum_card::Kinds::DifferentColors => {
                unreachable!("read above")
            }
        };
        if kinds != 0 {
            *terms.get_mut(count).ok_or(Full::here())? = (kinds, amount, term.uniform);
            count += 1;
        }
    }
    // An activation that makes no mana contributes no triggered additions (see CR 106.12a).
    if count == 0 && devotion.is_empty() && different.is_empty() {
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
        intrinsic: 0,
        replacement: None,
        price: ManaCost::NONE,
        terms: [EvaluatedTerm::default(); 8],
        own_term_count: 0,
        term_count: 0,
        type_produced: L::Mana::ZERO,
        consumed: a.consumes_permanent(),
        untaps: a.cost().untaps(),
        restricted,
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
        // The cards it reveals, or the counters it removes, are found as the payment is planned,
        // which chooses X too.
        counted: number == 0
            && removal.is_none()
            && (a.product().iter())
                .any(|term| !matches!(term.amount, Amount::Fixed(_) | Amount::X)),
        toll: Toll::of(s, t, slot, a),
        damage: 0,
    };
    let untapped;
    let changes = if a.cost().does(CostAction::Tap) {
        changes
    } else {
        untapped = if s.has_mana_changes() {
            changes::of_cost(s, t, slot, false)?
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
        let base = (changes.can_replace())
            .then(|| (terms.iter()).fold(0u64, |total, &(_, n, _)| total.saturating_add(n)));
        let replaced = base.map(|base| changes.products(base));
        let plain = [Product {
            mana: None,
            multiplier: changes.multiplier,
        }];
        let products = replaced.as_deref().unwrap_or(&plain);
        let prices = (prices.into_iter().flatten())
            .flat_map(|(price, first)| ways(price).map(move |price| (price, first)));
        for (price, first) in prices {
            let act = RichActivation {
                price,
                first,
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
        changes::matching(s, t, slot)?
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
    base: Option<u64>,
    product: Product,
    activations: &mut Vec<RichActivation<M>>,
) -> Result<(), Full> {
    let replacement = product
        .mana
        .map(|mana| [(mana.colors, u64::from(mana.amount), false)]);
    let terms = replacement.as_ref().map_or(terms, |term| &term[..]);
    let multiplier = product.multiplier;
    let mut count = 0;
    for &(kinds, amount, uniform) in terms {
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
    act.damage = changes.damage;
    act.type_produced = M::try_from_u64(changes.type_produced).ok_or(Full::here())?;
    act.counts_others = changes.counts_others;
    act.replacement = base.map(|base| (base, product));
    // No kind is added only for a tap that makes some of it, so every way to choose the kinds
    // makes the same: record the one activation where it is.
    // Folded, as comparing the arrays calls `memcmp` for every activation.
    if changes.if_produced.iter().fold(0, |any, n| any | n) == 0 {
        changes::append_extra_mana(
            &mut act.terms,
            count,
            &mut count,
            changes.fixed,
            changes.any_color,
        )?;
        act.term_count = u8::try_from(count).expect("fits u8");
        activations.push(act);
        return Ok(());
    }
    record_additions(act, changes, 0, changes.fixed, activations)
}
