//! What a pill or a banner says of an event the script announces.

use super::super::Notice;
use crate::protocol::{GameEvent, Side};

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
            natural,
            result_row,
            ..
        } => Some(Notice::DieRoll {
            player,
            sides,
            result,
            natural,
            result_row,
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
        // The viewer's own choice needs no telling.
        GameEvent::TopOrBottom { player, from_top } if player != Side::YOU => {
            Some(Notice::TopOrBottom { player, from_top })
        }
        GameEvent::ValueChosen { player, ref value } => Some(Notice::Chosen {
            player,
            value: value.clone(),
        }),
        // The sum matters more than one player's part, which the lands they tapped show.
        GameEvent::JoinedPayment { player, total, .. } => {
            Some(Notice::JoinedTotal { player, total })
        }
        GameEvent::PrizeClaimed { player } => Some(Notice::Prize { player }),
        _ => None,
    }
}
