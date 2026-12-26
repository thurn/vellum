//! What a pill or a banner says of an event the script announces.

use super::super::{Act, Notice};
use super::Builder;
use crate::protocol::{DayNight, GameEvent, PlayerView, Side};

impl Builder<'_> {
    /// Announces what no event tells of in a game whose cards do not listen for it, so that the
    /// views tell it: the Ring tempted a player, whose level rose above the one in `ring`, and
    /// it became day or night, which was `day_night` before.
    pub(super) fn announce_changes(
        &mut self,
        view: &PlayerView,
        ring: &[u8],
        day_night: Option<DayNight>,
    ) {
        for (at, (player, state)) in view.players.sides().enumerate() {
            if state.ring_level > ring.get(at).copied().unwrap_or(0) {
                let notice = Notice::RingTempts { player };
                self.emit(Act::Announce { notice }, None);
            }
        }
        if let Some(now) = view.day_night.filter(|now| Some(*now) != day_night) {
            let notice = Notice::DayNight { now };
            self.emit(Act::Announce { notice }, None);
        }
    }
}

/// What a pill or a banner says of `event`, if it is one that is announced.
pub(super) fn notice(event: &GameEvent) -> Option<Notice> {
    match *event {
        GameEvent::CoinFlip {
            player,
            won,
            source,
        } => Some(Notice::Coin {
            player,
            won,
            source,
        }),
        GameEvent::DieRolled {
            player,
            sides,
            result,
            ..
        } => Some(Notice::DieRoll {
            player,
            sides,
            result,
        }),
        GameEvent::Scry {
            player,
            top,
            bottom,
        } => Some(Notice::Scry {
            player,
            top,
            bottom,
        }),
        // Arena shows the opponent's surveil only as the trigger and the cards' moves, with
        // no result pill; the viewer's own surveil keeps its pill.
        GameEvent::Surveil {
            player: player @ Side::YOU,
            top,
            graveyard,
        } => Some(Notice::Surveil {
            player,
            top,
            graveyard,
        }),
        // The viewer's own choice needs no telling.
        GameEvent::TopOrBottom { player, from_top } if player != Side::YOU => {
            Some(Notice::TopOrBottom { player, from_top })
        }
        GameEvent::ValueChosen { player, ref value } => Some(Notice::Chosen {
            player,
            value: value.clone(),
        }),
        _ => None,
    }
}
