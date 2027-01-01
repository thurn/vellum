//! What a pill or a banner says of an event the script announces.

use super::super::{Notice, Table};
use crate::protocol::{GameEvent, Side};

/// What a pill or a banner says of `event`, if it is one that is announced. `table` is what the
/// seat is shown as it happens, which still has a token that the same view's later events destroy.
pub(super) fn notice(event: &GameEvent, table: &Table) -> Option<Notice> {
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
        GameEvent::CoinFace {
            player,
            heads,
            source,
            about,
        } => {
            let named = about.and_then(|slot| table.objects.get(&slot));
            Some(Notice::CoinFace {
                player,
                heads,
                source,
                about: named
                    .and_then(|object| object.copy_name.as_ref().or(object.name.as_ref()))
                    .filter(|name| !name.is_empty())
                    .cloned(),
            })
        }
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
