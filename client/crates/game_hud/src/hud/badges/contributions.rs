//! Seat contributions use the same plates, pictures and warning tint as shared badges.

use std::hash::{DefaultHasher, Hash, Hasher};

use game_table::words::Words;
use kit_base::tokens::color;
use vellum_messages::Msg;
use vellum_protocol::protocol::{BadgePlacement, PlayerView, SeatBadge, Side};

pub(super) struct Contribution<'a> {
    pub face: Option<&'a str>,
    badge: &'a SeatBadge,
}

pub(super) fn contributions(
    view: &PlayerView,
    side: Side,
) -> impl Iterator<Item = Contribution<'_>> {
    view.seat_badges(side)
        .filter(|badge| !matches!(badge.placement, BadgePlacement::Pager { .. }))
        .map(|badge| Contribution {
            face: view.badge_face(badge),
            badge,
        })
}

/// A change to a count, tip, order or visible picture must rebuild the HUD.
pub(super) fn key(view: &PlayerView, side: Side) -> u64 {
    if view.places.is_none() {
        return 0;
    }
    let mut key = DefaultHasher::new();
    for badge in view.seat_badges(side) {
        badge.hash(&mut key);
        view.badge_face(badge).hash(&mut key);
    }
    key.finish()
}

impl Contribution<'_> {
    pub(super) fn warning(&self) -> bool {
        self.badge.warning
    }

    pub(super) fn color(&self) -> [u8; 4] {
        if self.warning() {
            color::STAT_DOWN
        } else {
            color::TEXT
        }
    }

    pub(super) fn text(&self, words: &Words) -> String {
        words.format(&self.badge.text)
    }

    pub(super) fn fallback(&self) -> &Msg {
        match &self.badge.placement {
            BadgePlacement::Plate { fallback, .. } => fallback,
            _ => &self.badge.tip,
        }
    }

    pub(super) fn subtitle(&self, words: &Words) -> Option<String> {
        (self.face.is_some() || matches!(self.badge.placement, BadgePlacement::Plate { .. }))
            .then(|| words.format(&self.badge.tip))
    }

    pub(super) fn name(&self, words: &Words, side: Side) -> String {
        match &self.badge.placement {
            BadgePlacement::Plate { name, .. } => words.format(name),
            _ => format!("{} badge {}", side.label(), self.badge.key),
        }
    }
}
