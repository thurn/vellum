//! A card played, as a land or as a spell, for the triggers that wait for either.
//!
//! Implements: none. Classifies a cast and a land's entry as one kind of event.

use super::{Event, MatchedEvent, Reason};
use crate::layout::Layout;
use vellum_card::Zone;

impl<L: Layout> Event<L> {
    /// A spell cast or a land played as [`MatchedEvent::Played`], for a trigger on either from
    /// some zones, which [`Self::matched`] classified as [`MatchedEvent::Cast`] or
    /// [`MatchedEvent::Enters`] first.
    #[inline]
    pub const fn as_played(&self) -> Option<MatchedEvent<L>> {
        if let Event::Cast {
            spell,
            controller,
            from,
            ..
        } = *self
        {
            Some(MatchedEvent::Played {
                object: spell,
                player: Some(controller),
                from,
            })
        } else if let Event::ZoneChange {
            object,
            from,
            to: Zone::Battlefield,
            reason: Reason::Play,
            ..
        } = *self
        {
            Some(MatchedEvent::Played {
                object,
                player: None,
                from,
            })
        } else {
            None
        }
    }
}
