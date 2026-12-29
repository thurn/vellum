//! The players dealt damage together in the event of an ability that triggers once for all of them,
//! and the controller of the sources that dealt it.
//!
//! Implements: none. Stores the damaged players that a triggered ability names.

use super::{Cargo, CarriedObject, Fact, TriggerInfo};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::player_set::PlayerSet;
use crate::state::{AbilityRef, State, TriggeredAbility};

impl<L: Layout> State<L> {
    /// `info`, whose player is the controller of the sources of the damage, naming `player`, dealt
    /// damage by one of them. The group's handle takes the place of that controller, whom
    /// [`State::carried_linked_player`] then reads.
    ///
    /// # Errors
    ///
    /// [`Full`] if there is no room for the rows.
    #[cold]
    #[inline(never)]
    pub fn carry_damaged_player(
        &mut self,
        mut info: TriggerInfo<L>,
        player: Seat,
    ) -> Result<TriggerInfo<L>, Full> {
        debug_assert!(!info.carries_group());
        let controller = info.player();
        info.subject = self.free_group()?;
        self.carry_linked_player(info.subject, controller)?;
        self.add_damaged_player(info.subject, player)?;
        Ok(info)
    }

    /// Has the last `fired` abilities that `of` triggered for the sources of `controller`, which
    /// wait to be put on the stack, name `player` too, dealt damage in the same event. Several
    /// triggers of one ability, as an effect that has it trigger an additional time makes, hold
    /// one group between them.
    ///
    /// # Errors
    ///
    /// [`Full`] if there is no room for the row.
    #[cold]
    #[inline(never)]
    pub fn add_to_damaged_players(
        &mut self,
        of: AbilityRef<L, TriggeredAbility>,
        controller: Seat,
        fired: usize,
        player: Seat,
    ) -> Result<(), Full> {
        let mut groups: Vec<L::Index> = Vec::new();
        for waiting in self.triggers().iter().rev() {
            if groups.len() == fired {
                break;
            }
            if waiting.of == of
                && self.carried_linked_player(waiting.info) == Some(controller)
                && !groups.contains(&waiting.info.subject)
            {
                groups.push(waiting.info.subject);
            }
        }
        for group in groups {
            self.add_damaged_player(group, player)?;
        }
        Ok(())
    }

    /// The players that the ability with `info` names as dealt damage.
    pub fn carried_damaged_players(&self, info: TriggerInfo<L>) -> PlayerSet {
        let mut players = PlayerSet::NOBODY;
        if info.carries_group() {
            for row in self.carried_objects.iter() {
                if let Cargo::Fact(Fact::DamagedPlayer(player)) = row.what
                    && row.group == info.subject
                {
                    players.insert(player);
                }
            }
        }
        players
    }

    /// Has `group` hold `player`, once however often they are added.
    fn add_damaged_player(&mut self, group: L::Index, player: Seat) -> Result<(), Full> {
        let what = Cargo::Fact(Fact::DamagedPlayer(player));
        if (self.carried_objects.iter()).any(|row| row.group == group && row.what == what) {
            return Ok(());
        }
        self.carried_objects.push(CarriedObject {
            group,
            what,
            ..CarriedObject::default()
        })
    }
}
