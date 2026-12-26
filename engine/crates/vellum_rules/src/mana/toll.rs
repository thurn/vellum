//! What is taken of a player beside mana and objects: life and energy counters. The mana
//! abilities a payment activates take some, and what it pays for may take more once its mana is
//! paid, both from what the player has.
//!
//! Implements: none. Counts what the costs that `mana::production` and `casting::parts` pay take.

use vellum_kernel::UnsignedNumber as _;

use crate::card::Ability;
use crate::continuous::ability_cost::mana_life_added;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{CounterKind, State};
use crate::table::{Capability, GameTable, mana_energy, mana_life};

/// Life and energy counters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct Toll {
    pub(crate) life: u16,
    pub(crate) energy: u16,
}

impl Toll {
    pub(crate) const NONE: Toll = Toll { life: 0, energy: 0 };

    /// What the cost of the mana ability `a` of the permanent or card in `slot` takes, with the life
    /// that a static ability adds to it ([`mana_life_added`]).
    pub(crate) fn of<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, a: &Ability) -> Toll {
        Toll {
            life: u16::from(mana_life(a)) + u16::from(mana_life_added(s, t, slot)),
            energy: mana_energy(a).into(),
        }
    }

    pub(crate) const fn is_none(self) -> bool {
        self.life == 0 && self.energy == 0
    }

    /// Both together.
    pub(crate) const fn and(self, other: Toll) -> Toll {
        Toll {
            life: self.life.saturating_add(other.life),
            energy: self.energy.saturating_add(other.energy),
        }
    }

    /// This and `life` more life.
    pub(crate) const fn and_life(self, life: u16) -> Toll {
        self.and(Toll { life, energy: 0 })
    }
}

/// The energy counters `player` has.
pub(crate) fn energy_of<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> u64 {
    if t.can(Capability::PlayerCounters) {
        s.player_counters_of(player, CounterKind::Energy).to_u64()
    } else {
        0
    }
}

/// Whether `player` has the life and the energy that the cost of the mana ability `a` of the
/// permanent in `slot` takes (see CR 119.4 and see CR 118.3).
#[inline]
pub(crate) fn can_pay<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    a: &Ability,
) -> bool {
    let toll = Toll::of(s, t, slot, a);
    let energy = u64::from(toll.energy);
    life_pays(s, t, player, toll.life) && (energy == 0 || energy_of(s, t, player) >= energy)
}

/// Whether `player` can pay the life that a static ability adds to the mana abilities of the
/// permanent in `slot`, all that the one a basic land type gives it takes.
#[inline]
pub(crate) fn can_pay_added<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> bool {
    life_pays(s, t, player, mana_life_added(s, t, slot).into())
}

pub(super) fn life_pays<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, life: u16) -> bool {
    life == 0
        || (crate::game::life::pays_for_mana(s, t, player)
            && s.has_life_to_pay(player, u8::try_from(life).unwrap_or(u8::MAX)))
}
