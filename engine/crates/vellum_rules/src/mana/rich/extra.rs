//! The sources the rich path plans with beside the plain classes.
//!
//! Implements: none. Holds what `mana::rich` found of a player's priced mana abilities.

use crate::bitboard::Bitboard;
use crate::card::ManaCost;
use crate::fixed::Full;
use crate::layout::{Layout, Small};

use super::super::KINDS;
use super::super::firsts::FirstUse;
use super::super::limits::ExhaustUse;
use super::super::toll::Toll;
use super::terms::Outcome;
use super::{RichActivation, payability};

/// A class of interchangeable sources the plain classes cannot say: permanents with a priced mana
/// ability ([`crate::table::is_priced`]) or a mana ability whose product one [`crate::card::ManaSet`] cannot say.
#[derive(Clone, Debug)]
#[allow(clippy::struct_excessive_bools)] // Each is one independent fact about the source.
pub(crate) struct Extra<L: Layout = Small> {
    pub(in crate::mana) members: Bitboard<L::Slot>,
    pub(in crate::mana) count: u8,
    /// Maximum output of one activation, before paying its price.
    pub(in crate::mana) most: u64,
    pub(super) free: std::cell::OnceCell<Option<payability::FreeCapacity>>,
    pub(super) outcomes: std::cell::OnceCell<Result<Vec<Outcome<L::Mana>>, Full>>,
    pub(in crate::mana) least: crate::query::DefinitionKey<L::Card>,
    pub(in crate::mana) activations: Vec<RichActivation<L::Mana>>,
    /// Whether its one member may be activated `count` times without {T}, once for each counter
    /// its cost removes or as often as its limit allows, rather than each of `count` permanents
    /// once.
    pub(in crate::mana) repeats: bool,
    /// Whether its one member may be activated as often as its price can be paid
    /// ([`crate::table::is_unlimited`]), which `count` then does not bound for a payment
    /// ([`super::unlimited`]).
    pub(in crate::mana) unlimited: bool,
    /// Whether an activation of it takes life or energy and the player has too little for all the
    /// activations of their sources that do ([`super::Sources::life`],
    /// [`super::Sources::energy`]), so that a payment cannot make them all. Always so of life paid
    /// for mana ([`super::paid_life`]) and of an unlimited ability whose cost is life alone
    /// ([`super::repeats`]).
    pub(in crate::mana) bound: bool,
    /// Whether it activates an exhaust ability while the player may activate one again that was
    /// activated before, or an ability of an artifact while the first of the turn costs less, so
    /// that when it does so matters ([`super::Sources::reuses`], [`super::Sources::firsts`]).
    pub(in crate::mana) ordered: bool,
}

impl<M: Copy> RichActivation<M> {
    /// The life and energy it takes from the payer in all: those of its cost, and the damage its
    /// source deals them after its mana, which plans are ranked by. Where a cost takes life too, the
    /// damage leaves less for it, but is dealt however little is left ([`super::unlimited::Budget`]).
    pub(in crate::mana) fn takes(&self) -> Toll {
        self.toll.and_life(self.damage)
    }

    /// Whether its cost sacrifices or exiles its source or removes counters from it.
    pub(in crate::mana) fn uses_up(&self) -> bool {
        self.consumed || self.removes.is_some() || self.number > 0
    }
}

impl<L: Layout> Extra<L> {
    /// Leaves only the activations that `keep` accepts.
    pub(in crate::mana) fn keep_activations(
        &mut self,
        keep: impl Fn(&RichActivation<L::Mana>) -> bool,
    ) {
        self.activations.retain(keep);
        self.most = (self.activations.iter())
            .map(RichActivation::total_mana)
            .max()
            .unwrap_or(0);
        self.free = std::cell::OnceCell::new();
        self.outcomes = std::cell::OnceCell::new();
    }

    /// Whether a payment may activate all of it up front, since more mana never makes a cost
    /// unpayable: its activations take no mana, nor life or energy the payment may need for others, nor
    /// keep an exhaust ability from being activated again, nor change what the ability of an
    /// artifact costs.
    pub(in crate::mana) fn is_free(&self) -> bool {
        !self.bound
            && !self.ordered
            && self
                .activations
                .iter()
                .all(|a| a.price.is_zero() && a.doubles_unspent == 0)
    }

    /// The most life one of its activations takes ([`RichActivation::takes`]), and the most energy.
    pub(in crate::mana) fn toll(&self) -> Toll {
        self.activations.iter().fold(Toll::NONE, |most, a| Toll {
            life: most.life.max(a.takes().life),
            energy: most.energy.max(a.toll.energy),
        })
    }

    /// Enumerates the products for a plan, reusing the outcomes if a payability check kept them.
    pub(super) fn each_outcome(&self, mut f: impl FnMut(Outcome<L::Mana>)) -> Result<(), Full> {
        if let Some(cached) = self.outcomes.get() {
            let cached = cached.as_ref().map_err(|&err| err)?;
            for &outcome in cached {
                f(outcome);
            }
            return Ok(());
        }
        for (activation, act) in self.activations.iter().enumerate() {
            act.each_made_split(&mut |unrestricted, restricted| {
                f(Outcome {
                    activation,
                    unrestricted,
                    restricted,
                });
                Ok(true)
            })?;
        }
        Ok(())
    }

    /// Keeps the concrete outcomes for repeated two-kind payability queries.
    pub(super) fn outcomes(&self) -> Result<&[Outcome<L::Mana>], Full> {
        self.outcomes
            .get_or_init(|| {
                let mut outcomes = Vec::new();
                self.each_outcome(|outcome| outcomes.push(outcome))?;
                Ok(outcomes)
            })
            .as_deref()
            .map_err(|&err| err)
    }
}

/// An activation of a priced extra a plan may make, with what it makes; the payment of its
/// price is chosen once the order of the activations is.
#[derive(Clone, Copy)]
pub(super) struct Priced<M> {
    pub(super) extra: u16,
    pub(super) activation: usize,
    pub(super) price: ManaCost,
    /// The life and energy it takes.
    pub(super) toll: Toll,
    /// The damage its source deals after its mana ([`RichActivation::damage`]).
    pub(super) damage: u16,
    /// Whether it exchanges mana for no more mana, as often as a payment likes
    /// ([`super::exchanges`]).
    pub(super) exchanges: bool,
    pub(super) exhaust: ExhaustUse,
    pub(super) first: FirstUse,
    /// Whether it exerts its source for mana that does something to the spell paid for
    /// ([`super::prune::is_wasteful`]).
    pub(super) exerts_to_ride: bool,
    pub(super) made: [M; KINDS],
    pub(super) restricted_made: [M; KINDS],
    /// Which mana kinds this activation doubles from unspent mana after paying its price.
    pub(super) doubles_unspent: u8,
    /// Multiplier applied to [`Self::doubles_unspent`] (1 when none).
    pub(super) doubles_multiplier: u64,
}

impl<M: vellum_kernel::UnsignedNumber> Priced<M> {
    /// How much mana of each kind it makes, whatever that mana may pay.
    pub(super) fn makes(&self) -> [u64; KINDS] {
        std::array::from_fn(|k| {
            (self.made[k].to_u64()).saturating_add(self.restricted_made[k].to_u64())
        })
    }

    /// Adds what it makes to the mana of each kind in `to`.
    pub(super) fn add_made(&self, to: &mut [u64; KINDS]) {
        for (n, made) in to.iter_mut().zip(self.makes()) {
            *n = n.saturating_add(made);
        }
    }
}
