//! The tabs of the browsers that show one zone at a time.

use vellum_messages::Msg;

use crate::prompt::Lies;
use crate::protocol::{Side, ZoneName};

/// The words of a tab that shows the cards of one zone, where Arena has words for it: the
/// viewer's library and graveyard, and the opponent's graveyard. A tab with `picked` cards of
/// its zone picked says how many (UI Conventions, exception 13).
pub(in crate::prompt) fn zone_tab(lies: Lies, picked: usize) -> Option<Msg> {
    let count = i64::try_from(picked).unwrap_or(i64::MAX);
    Some(match (lies.player, lies.zone, picked) {
        (Side::YOU, ZoneName::Library, 0) => Msg::prompt_zone_tab_your_library(),
        (Side::YOU, ZoneName::Graveyard, 0) => Msg::prompt_zone_tab_your_graveyard(),
        (Side::OPPONENT, ZoneName::Graveyard, 0) => Msg::prompt_zone_tab_opponent_graveyard(),
        (Side::YOU, ZoneName::Library, _) => Msg::prompt_zone_tab_picked_your_library(count),
        (Side::YOU, ZoneName::Graveyard, _) => Msg::prompt_zone_tab_picked_your_graveyard(count),
        (Side::OPPONENT, ZoneName::Graveyard, _) => {
            Msg::prompt_zone_tab_picked_opponent_graveyard(count)
        }
        _ => return None,
    })
}
