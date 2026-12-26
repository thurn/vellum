//! What a player is paying for as they choose how many symbols of a color to pay with life
//! ([`super::Pending::ColorForLife`]).
//!
//! Implements: none. Stores a payment while it waits for a decision.

use vellum_card::{Cost, Door, ManaCost, ObjectAbility};

use crate::ids::Seat;
use crate::layout::{Layout, Small};
use crate::player_set::PlayerSet;

/// A payment that is neither a spell's, an activation's on the stack nor a resolving effect's,
/// of which nothing is paid yet. The rest of its mana is asked by the pending question of its
/// own that each variant names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ColorForLife<L: Layout = Small> {
    /// Turning the permanent in `slot` face up for `cost` ([`super::Pending::TurningFaceUp`]).
    FacingUp { slot: L::Slot, cost: Cost },
    /// Unlocking the door `door` of the Room in `slot` ([`super::Pending::UnlockingDoor`]).
    Unlocking {
        player: Seat,
        slot: L::Slot,
        door: Door,
        cost: ManaCost,
    },
    /// Plotting the top card of `player`'s library, in `slot`, for its mana cost
    /// ([`super::Pending::PlottingTop`]).
    Plotting {
        player: Seat,
        slot: L::Slot,
        cost: ManaCost,
    },
    /// Attacking with the creatures declared ([`super::Pending::PayingToAttack`]).
    Attacking { cost: ManaCost<L::Mana> },
    /// Blocking after the defenders in `done` ([`super::Pending::PayingToBlock`]).
    Blocking {
        player: Seat,
        cost: ManaCost<L::Mana>,
        done: PlayerSet,
    },
    /// Activating the mana ability `ability` of the permanent in `slot`
    /// ([`super::Pending::ManaPrice`]), with the `x` announced for it.
    Price {
        slot: L::Slot,
        ability: ObjectAbility,
        cost: ManaCost,
        x: u8,
    },
}

impl<L: Layout> ColorForLife<L> {
    /// The total cost to attack, if that is what is paid.
    pub fn attacking(&self) -> Option<ManaCost<L::Mana>> {
        match *self {
            Self::Attacking { cost } => Some(cost),
            Self::FacingUp { .. }
            | Self::Unlocking { .. }
            | Self::Plotting { .. }
            | Self::Blocking { .. }
            | Self::Price { .. } => None,
        }
    }

    /// The same payment in another layout, with its slot and its amount of mana carried over.
    pub fn map<M: Layout>(
        self,
        to_slot: impl FnOnce(L::Slot) -> M::Slot,
        to_mana: impl FnOnce(L::Mana) -> M::Mana,
    ) -> ColorForLife<M> {
        match self {
            Self::FacingUp { slot, cost } => ColorForLife::FacingUp {
                slot: to_slot(slot),
                cost,
            },
            Self::Unlocking {
                player,
                slot,
                door,
                cost,
            } => ColorForLife::Unlocking {
                player,
                slot: to_slot(slot),
                door,
                cost,
            },
            Self::Plotting { player, slot, cost } => ColorForLife::Plotting {
                player,
                slot: to_slot(slot),
                cost,
            },
            Self::Attacking { cost } => ColorForLife::Attacking {
                cost: cost.map_generic(to_mana),
            },
            Self::Blocking { player, cost, done } => ColorForLife::Blocking {
                player,
                cost: cost.map_generic(to_mana),
                done,
            },
            Self::Price {
                slot,
                ability,
                cost,
                x,
            } => ColorForLife::Price {
                slot: to_slot(slot),
                ability,
                cost,
                x,
            },
        }
    }
}
