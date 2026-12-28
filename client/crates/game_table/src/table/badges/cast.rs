//! The corner badge that says how a card off the battlefield was, or can be, cast.

use kit_frame::frame::Sprite;
use vellum_protocol::protocol::{ExileCastKind, ObjectView, PaidCost, ZoneName};

use super::Badges;
use crate::faces::ListedFace;

impl Badges {
    /// The corner badge of `object`, if it has one: the sprite is `None` until its atlas page
    /// arrives. An Adventure card wears the book in a hand and on the stack whichever half was
    /// cast, as in MTG Arena (`LegP5lqmrmY` 37:58.5, `iRr-GeSF0lI` 52:46). A spell on the stack
    /// wears the mark of the cost it was `cast_for`.
    pub(super) fn cast_icon(
        &self,
        object: &ObjectView,
        face: Option<&ListedFace>,
        cast_for: Option<&PaidCost>,
    ) -> Option<&Option<Sprite>> {
        match (object.zone, object.exile_cast_kind) {
            (ZoneName::Exile, Some(ExileCastKind::Adventure)) => Some(&self.book),
            (ZoneName::Exile, Some(ExileCastKind::Warp)) => Some(&self.warp),
            (ZoneName::Exile, Some(ExileCastKind::Airbend)) => Some(&self.airbend),
            (ZoneName::Exile, Some(ExileCastKind::Plot)) => Some(&self.plot),
            (ZoneName::Stack, _) if face.is_some_and(ListedFace::is_omen_active) => {
                Some(&self.omen)
            }
            (ZoneName::Hand | ZoneName::Stack, _)
                if face.is_some_and(ListedFace::is_adventure_card) =>
            {
                Some(&self.book)
            }
            // Besides a cost with life in it, the view gives a cost in a graveyard only to a
            // card with mayhem as its one way to be cast (`ObjectView::cost`).
            (ZoneName::Graveyard, _) if object.cost.is_some() && !object.costs_life() => {
                Some(&self.mayhem)
            }
            (ZoneName::Stack, _) if cast_for == Some(&PaidCost::BeamMeUp) => Some(&self.warp),
            (ZoneName::Stack, _) if cast_for == Some(&PaidCost::WebSlinging) => Some(&self.web),
            (ZoneName::Stack, _) if cast_for == Some(&PaidCost::Mayhem) => Some(&self.mayhem),
            (ZoneName::Stack, _) if cast_for == Some(&PaidCost::Gift) => Some(&self.gift),
            (ZoneName::Stack, _) if cast_for == Some(&PaidCost::Spectacle) => Some(&self.spectacle),
            // The broken chain of a card with escape. The view gives it in a hand, in a graveyard and on
            // the stack, however the spell was cast (`G-0349Izc0U` 4:58, `wF9V0THz2Ms` 14:33).
            _ if object.escape => Some(&self.escape),
            // Both players see these on the spell, whether or not an artifact was tapped for it
            // or a permanent has left (`Q-Hlet3WXig` 33:50.0, `5UHzpVvUkfI` 48:42.0).
            (ZoneName::Stack, _) if has_line(face, "Improvise") => Some(&self.improvise),
            (ZoneName::Stack, _) if has_line(face, "Revolt") => Some(&self.revolt),
            _ => None,
        }
    }
}

/// Whether a line of the rules text on `face` starts with `word`, as a keyword or an ability word.
/// The plate of an ability says only that ability, which is not a spell.
fn has_line(face: Option<&ListedFace>, word: &str) -> bool {
    face.filter(|face| face.plate.is_none())
        .and_then(|face| face.text.rules.as_deref())
        .is_some_and(|rules| {
            rules.lines().any(|line| {
                (line.strip_prefix(word))
                    .is_some_and(|rest| !rest.starts_with(char::is_alphanumeric))
            })
        })
}
