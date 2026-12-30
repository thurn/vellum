//! The player linked to a departed permanent's waiting abilities (see [CR 608.2h]), and the player
//! attacked by the creatures that an ability carries.
//!
//! Implements: none. Carries a linked player seat in a trigger's cargo group.
//!
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h

use super::{Cargo, CarriedObject, Fact, TriggerInfo};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::State;

impl<L: Layout> State<L> {
    /// All pending copies of a trigger share the last linked player for the same departed source.
    ///
    /// # Errors
    ///
    /// If the carried-objects store has no room.
    pub(crate) fn carry_linked_player(
        &mut self,
        group: L::Index,
        player: Seat,
    ) -> Result<(), Full> {
        let note = CarriedObject {
            group,
            what: Cargo::Fact(Fact::LinkedPlayer(player)),
            ..CarriedObject::default()
        };
        for row in self.carried_objects.as_mut_slice() {
            if row.group == group && matches!(row.what, Cargo::Fact(Fact::LinkedPlayer(_))) {
                *row = note;
                return Ok(());
            }
        }
        self.carried_objects.push(note)
    }

    /// Has the group that `info` carries name the player of its event, whose place the group's handle
    /// takes: the player whom creatures attack (Squall, Gunblade Duelist's "defending player"), or
    /// the one who put counters. Its ability reads the player with
    /// [`State::carried_linked_player`].
    ///
    /// # Errors
    ///
    /// If the carried-objects store has no room.
    #[cold]
    #[inline(never)]
    pub fn carry_player(&mut self, info: TriggerInfo<L>, player: Seat) -> Result<(), Full> {
        debug_assert!(info.carries_group());
        self.carry_linked_player(info.subject, player)
    }

    /// The last linked player carried by an ability of a permanent that has left, or the player
    /// of the event that made an ability with a group trigger ([`State::carry_player`]).
    pub fn carried_linked_player(&self, info: TriggerInfo<L>) -> Option<Seat> {
        if !info.carries_group() {
            return None;
        }
        self.carried_objects.iter().find_map(|row| match row.what {
            Cargo::Fact(Fact::LinkedPlayer(player)) if row.group == info.subject => Some(player),
            Cargo::Object(_) | Cargo::Fact(_) => None,
        })
    }
}
