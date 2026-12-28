//! What a plan that taps costly sources costs its payer: the life the mana abilities of those
//! sources take, as "{T}: Add {C}{C}. This land deals 2 damage to you." takes 2.
//!
//! Implements: none. Ranks the mana solver's plans by the price of their sources.

use vellum_kernel::Number as _;

use crate::card::{Amount, Effect, Players, Recipients};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::{GameTable, is_costly};

use super::super::firsts::FirstUse;
use super::super::limits::ExhaustUse;
use super::super::remembered::Paying;
use super::super::rich::Extra;
use super::super::solver::PlanRef;
use super::super::toll::Toll;
use super::{Class, Sources};

/// Of a payer whose sources include costly classes ([`Class::is_costly`]) or a mana ability that
/// takes life or energy ([`Toll`]), the life they have and what one tap of each costly
/// class's source costs them in life. Found once as the sources are, and only for a payer with
/// such a source.
#[derive(Clone, Debug, Default)]
pub(crate) struct LifePrices {
    life: i64,
    /// The index of each costly class, and the life one tap of its source costs.
    prices: Vec<(u8, u32)>,
}

impl LifePrices {
    /// The prices of the costly classes among `classes`, which `player` controls.
    #[cold]
    #[inline(never)]
    pub(super) fn of<L: Layout>(
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        classes: &[Class<L>],
    ) -> LifePrices {
        let prices = (classes.iter().enumerate())
            .filter(|(_, c)| c.is_costly())
            .map(|(i, c)| {
                let member = c.members.min(|m| m).expect("a class has a member");
                let i = u8::try_from(i).expect("a class index fits in a byte");
                (i, source_price(s, t, member))
            })
            .collect();
        LifePrices {
            life: s.player(player).life().to_i64(),
            prices,
        }
    }
}

/// The most life one of the costly mana abilities of the permanent in `slot` costs its
/// controller: the damage it deals them and the life they lose, of fixed amounts. The source's
/// controller chooses which ability to activate for the kind of mana a plan taps it for, so
/// this is what it costs at most, which says no plan is safe that may not be.
fn source_price<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> u32 {
    s.abilities(t, slot)
        .filter(|(_, a)| is_costly(a))
        .map(|(_, a)| a.after_mana().iter().map(life_price).sum())
        .max()
        .unwrap_or(0)
}

/// The life one instruction after a mana ability's mana takes from the ability's controller:
/// "deals 2 damage to you" takes 2 (unless it is prevented, which the plan does not count on),
/// "you lose 1 life" takes 1.
fn life_price(effect: &Effect) -> u32 {
    if let Effect::DealDamage {
        to: Recipients::Players(Players::You),
        amount: Amount::Fixed(n),
    }
    | Effect::LoseLife {
        player: Players::You,
        amount: Amount::Fixed(n),
    } = *effect
    {
        u32::from(n)
    } else {
        0
    }
}

impl<L: Layout> Sources<L> {
    /// Records what the mana abilities of `extras` that take life or energy cost: that plans are
    /// ranked by it ([`Sources::price`]), and where the player has too little for every
    /// activation, how much they may take together (see CR 119.4 and see CR 118.3). A plan makes the activations that take
    /// only life before it taps the sources that deal its payer damage, and those with a price
    /// in mana after, so that damage counts against the life where any has one.
    #[cold]
    #[inline(never)]
    pub(super) fn price_life(
        &mut self,
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        paying: Paying<L>,
    ) {
        if self.costly.is_none() {
            self.costly = Some(Box::new(LifePrices::of(s, t, player, self.classes())));
        }
        // Damage alone is dealt however little life there is, so it bounds nothing.
        let costs_life =
            (self.extras.iter().flat_map(|e| &e.activations)).any(|a| a.toll.life != 0);
        let mut have = if costs_life {
            paying.life_for_mana(s, t, player)
        } else {
            u64::MAX
        };
        let priced =
            |e: &Extra<L>| (e.activations.iter()).any(|a| a.toll.life != 0 && !a.price.is_zero());
        if self.extras.iter().any(priced)
            && let Some(prices) = &self.costly
        {
            let damage = (prices.prices.iter())
                .map(|&(i, n)| u64::from(self.classes()[usize::from(i)].count()) * u64::from(n))
                .fold(0, u64::saturating_add);
            have = have.saturating_sub(damage);
        }
        let all = (self.extras.iter())
            .map(|e| u64::from(e.count) * u64::from(e.toll().life))
            .fold(0, u64::saturating_add);
        if all > have {
            self.life = Some(have);
            for e in &mut self.extras {
                e.bound = e.toll().life != 0;
            }
        }
        let all = (self.extras.iter())
            .map(|e| u64::from(e.count) * u64::from(e.toll().energy))
            .fold(0, u64::saturating_add);
        if all != 0 {
            let have = paying.energy_for_mana(s, t, player);
            if all > have {
                self.energy = Some(have);
                for e in &mut self.extras {
                    e.bound |= e.toll().energy != 0;
                }
            }
        }
    }

    /// These sources once a mana ability has taken `toll` and is `exhaust`, `None` where that
    /// changes nothing they may take: an exhaust ability keeps any other from being activated
    /// again (see CR 702.177b), and one of an artifact is the first of the turn, if it is `first`.
    pub(in crate::mana) fn after(
        &self,
        toll: Toll,
        exhaust: ExhaustUse,
        first: FirstUse,
    ) -> Option<Self> {
        let reuses = self.reuses && exhaust == ExhaustUse::None;
        let less = |have: Option<u64>, taken: u16| have.map(|n| n.saturating_sub(taken.into()));
        let life = less(self.life, toll.life);
        let energy = less(self.energy, toll.energy);
        let firsts = self.firsts.after(first).unwrap_or_default();
        let changed = life != self.life
            || energy != self.energy
            || reuses != self.reuses
            || firsts != self.firsts;
        changed.then(|| Sources {
            life,
            energy,
            reuses,
            firsts,
            ..self.clone()
        })
    }

    /// How many costly sources a plan taps ([`Class::is_costly`]) and mana abilities that take
    /// life or energy it activates, and whether the life their
    /// mana abilities take would bring its payer to 0 or less: `(false, 0)` where no source is
    /// costly. Plans are ranked by this before any other outcome: a plan taps a costly source
    /// only where every plan tapping fewer would cost the payer the game.
    #[inline]
    pub(in crate::mana) fn price(&self, plan: PlanRef<'_, L>) -> (bool, u16) {
        match &self.costly {
            None => (false, 0),
            Some(prices) => self.costly_price(prices, plan),
        }
    }

    #[cold]
    #[inline(never)]
    fn costly_price(&self, prices: &LifePrices, plan: PlanRef<'_, L>) -> (bool, u16) {
        let mut taps = 0_u16;
        let mut life = 0_i64;
        for &(i, price) in &prices.prices {
            let n = plan.taps[usize::from(i)];
            taps += u16::from(n);
            life += i64::from(n) * i64::from(price);
        }
        if let Some(sequence) = plan.sequence {
            let (count, taken) = sequence.life(&self.extras);
            taps += count;
            life += taken;
        }
        (life > 0 && prices.life - life <= 0, taps)
    }
}
