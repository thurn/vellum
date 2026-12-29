//! Seat contributions use the same plate, picture and warning tint as commander damage.

use std::borrow::Cow;
use std::hash::{DefaultHasher, Hash, Hasher};

use game_table::words::Words;
use kit_base::tokens::color;
use vellum_messages::Msg;
use vellum_protocol::protocol::{ObjectId, PlayerView, SeatBadge, Side};

pub(super) struct Contribution<'a> {
    pub face: Option<&'a str>,
    pub badge: Cow<'a, SeatBadge>,
    pub commander: Option<ObjectId>,
}

/// Preserve the names and numbers of existing Commander games and recordings.
pub(super) fn contributions(
    view: &PlayerView,
    side: Side,
) -> impl Iterator<Item = Contribution<'_>> {
    let hits = view.players.at(side).commander_damage.iter().map(|damage| {
        let badge = SeatBadge {
            key: damage.from.to_string(),
            card: Some(damage.from),
            text: Msg::literal(damage.amount.to_string()),
            tip: Msg::hud_badge_commander_damage(),
            // CR 903.10a loses the game at 21. Warn a few points earlier.
            warning: damage.amount >= 15,
        };
        Contribution {
            face: view.badge_face(&badge),
            badge: Cow::Owned(badge),
            commander: Some(damage.from),
        }
    });
    hits.chain(view.seat_badges(side).map(|badge| Contribution {
        face: view.badge_face(badge),
        badge: Cow::Borrowed(badge),
        commander: None,
    }))
}

/// A change to the text, tip, order or visible picture must rebuild the HUD.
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
    pub(super) fn color(&self) -> [u8; 4] {
        if self.badge.warning {
            color::STAT_DOWN
        } else {
            color::TEXT
        }
    }

    pub(super) fn title(&self, words: &Words) -> String {
        if self.commander.is_some() {
            words.format(&Msg::hud_badge_commander())
        } else {
            words.format(&self.badge.tip)
        }
    }

    pub(super) fn name(&self, words: &Words, title: &str, side: Side) -> String {
        let Some(slot) = self.commander else {
            return format!("{} badge {}", side.label(), self.badge.key);
        };
        let label = words.lower(&words.format(&self.badge.tip));
        let id = if self.face.is_none() {
            format!(" {slot}")
        } else {
            String::new()
        };
        match side.index() {
            0 => format!("Your {label} from {title}{id}"),
            1 => format!("Opponent's {label} from {title}{id}"),
            n => format!("Opponent {n}'s {label} from {title}{id}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vellum_protocol::protocol::{
        CommanderDamage, ObjectView, PlayerState, TablePlaces, ZoneName,
    };

    #[test]
    fn active_places_keep_commander_numbers_and_tips() {
        let mut view = PlayerView::neutral(PlayerState::neutral(40), PlayerState::neutral(40));
        let slot = ObjectId(7);
        view.objects.push(ObjectView::card(
            slot,
            "Leader",
            ZoneName::Command,
            Side::OPPONENT,
            Side::OPPONENT,
        ));
        view.players
            .you_mut()
            .commander_damage
            .push(CommanderDamage {
                from: slot,
                amount: 15,
            });
        let words = Words::english();
        let hit = contributions(&view, Side::YOU).next().unwrap();
        assert_eq!(words.format(&hit.badge.text), "15");
        assert_eq!(words.format(&hit.badge.tip), "Commander damage");
        assert_eq!(hit.color(), color::STAT_DOWN);
        assert_eq!(hit.face, Some("Leader"));
        assert_eq!(
            hit.name(&words, "Leader", Side::YOU),
            "Your commander damage from Leader"
        );
        let mut places = TablePlaces::default();
        for (name, count) in [("one", 3), ("two", 5)] {
            places.badges.push((
                Side::YOU,
                SeatBadge {
                    key: name.to_owned(),
                    card: None,
                    text: Msg::hud_badge_count(count),
                    tip: Msg::hud_badge_emblem(),
                    warning: false,
                },
            ));
        }
        view.places = Some(places.into());
        let texts: Vec<_> = contributions(&view, Side::YOU)
            .map(|p| words.format(&p.badge.text))
            .collect();
        assert_eq!(texts, ["15", "x3", "x5"]);
        let before = key(&view, Side::YOU);
        std::sync::Arc::make_mut(view.places.as_mut().unwrap())
            .badges
            .swap(0, 1);
        assert_ne!(key(&view, Side::YOU), before);
    }
}
