//! One way to activate a mana ability of a rich source, and the mana it can make.
//!
//! Implements: none. Enumerates what `mana::rich`'s activations make.

use vellum_card::CounterKind;
use vellum_kernel::UnsignedNumber;

use super::super::KINDS;
use super::super::changes::Product;
use super::super::firsts::FirstUse;
use super::super::limits::ExhaustUse;
use super::super::toll::Toll;
use super::RichSupply;
use super::assign::{assign_each_of, assign_term_units, assign_terms};
use super::terms::EvaluatedTerm;
use crate::card::{ManaCost, ObjectAbility};
use crate::fixed::Full;

/// One mana ability on an [`super::Extra`] permanent, with its terms evaluated for the board now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(clippy::struct_excessive_bools)] // Each is one independent fact about the activation.
pub(in crate::mana) struct RichActivation<M> {
    /// `None` for the intrinsic mana ability of a basic land type (see CR 305.6).
    pub(super) ability: Option<ObjectAbility>,
    /// The kind of an intrinsic ability or the chosen devotion color, before replacements.
    pub(super) original_kind: u8,
    /// The original amount and kinds, and the selected replacement outcome.
    pub(super) replacement: Option<((u64, u8), Product)>,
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
    /// By kind, the restricted mana that other effects add to a tap for this ability while the payment
    /// is one that it may pay ([`vellum_card::ManaChange::MayAddRestricted`]). Like the mana of a
    /// `restricted` ability it pays only the cost.
    pub(super) reserved: [u8; KINDS],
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
    /// Which mana kinds this activation adds again from the player's unspent mana pool after
    /// paying its price (bit `k` = `ManaColor::ALL[k]`, as `Amount::UnspentManaOf(You, color)`).
    pub(super) doubles_unspent: u8,
    /// Multiplier applied to [`Self::doubles_unspent`] from mana-multiplying replacement effects
    /// (1 when none).
    pub(super) doubles_multiplier: u64,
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
        self.colored
            && !self.fewer
            && self.price.is_zero()
            && self.takes().is_none()
            && self.doubles_unspent == 0
    }

    /// Whether any term of this activation doubles unspent mana in its controller's mana pool.
    pub(in crate::mana) fn doubles_unspent(&self) -> bool {
        self.doubles_unspent != 0
    }

    /// Adds to `made` the mana produced by [`Self::doubles_unspent`] from the unrestricted
    /// `pool_after_price` and `restricted_pool` unspent mana left after paying this activation's
    /// price.
    pub(super) fn doubled_made(
        &self,
        pool_after_price: [M; KINDS],
        restricted_pool: [u64; KINDS],
        mut made: [M; KINDS],
    ) -> Result<[M; KINDS], Full> {
        if self.doubles_unspent != 0 {
            for (k, slot) in made.iter_mut().enumerate() {
                if self.doubles_unspent & (1 << k) != 0 {
                    let unspent = pool_after_price[k]
                        .to_u64()
                        .saturating_add(restricted_pool[k]);
                    let added = unspent
                        .checked_mul(self.doubles_multiplier)
                        .ok_or(Full::here())?;
                    let added = M::try_from_u64(added).ok_or(Full::here())?;
                    *slot = slot.checked_add(added).ok_or(Full::here())?;
                }
            }
        }
        Ok(made)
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
            .saturating_add(self.total_reserved())
    }

    /// How much restricted mana other effects add to a tap for it.
    pub(super) fn total_reserved(&self) -> u64 {
        self.reserved.iter().map(|&n| u64::from(n)).sum()
    }

    /// `made`, the restricted mana one activation makes, without what other effects added.
    pub(super) fn own_restricted(&self, mut made: [M; KINDS]) -> [M; KINDS] {
        for (made, &n) in made.iter_mut().zip(&self.reserved) {
            *made = made.checked_sub(n.into()).unwrap_or(M::ZERO);
        }
        made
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
    /// own terms are restricted when `self.restricted`; triggered mana is unrestricted, but for what
    /// is `reserved`.
    pub(in crate::mana) fn each_made_split(
        &self,
        f: &mut dyn FnMut([M; KINDS], [M; KINDS]) -> Result<bool, Full>,
    ) -> Result<bool, Full> {
        if self.total_reserved() == 0 {
            return self.each_own_split(f);
        }
        self.each_own_split(&mut |made, mut restricted| {
            for (restricted, &n) in restricted.iter_mut().zip(&self.reserved) {
                *restricted = restricted.checked_add(n.into()).ok_or(Full::here())?;
            }
            f(made, restricted)
        })
    }

    /// [`RichActivation::each_made_split`] without what is `reserved`.
    fn each_own_split(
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
        if !self.restricted && self.type_produced.is_zero() && self.total_reserved() == 0 {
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
