//! The phone's way into an exile pile whose graveyard is empty. The phone draws no exile pile
//! and lists exiled cards in the graveyard's viewer (docs/ui-conventions.md, "The phone"), but
//! an empty graveyard has no pile to press, so a button named for exile stands in its place.

use glam::Vec2;
use kit_base::tokens::type_style;
use kit_ui::element::{Anchor, Element, holder};
use kit_ui::widgets::button::{ButtonStyle, ButtonTone, ButtonWidth, button_styled};
use vellum_messages::Msg;
use vellum_protocol::protocol::{PlayerView, Side, ZoneName};

use super::HudIn;
use super::piles::pile_cards;
use super::viewer::{Message, pile_title};
use crate::inspect::Viewed;
use game_table::table::in_hand_fan;

/// Which buttons `view` calls for, by side, the shared pile's last, so that the screen is built
/// again when they change.
#[must_use]
pub fn held(view: Option<&PlayerView>) -> [bool; SLOTS] {
    let mut held = [false; SLOTS];
    let Some(view) = view else {
        return held;
    };
    if view.shared.is_some() {
        held[SLOTS - 1] = only_exile(view, None);
        return held;
    }
    for (side, _) in view.players.sides() {
        held[side.index()] = only_exile(view, Some(side));
    }
    held
}

/// One for each of a game's six seats, and one for the shared pile.
pub const SLOTS: usize = 7;

/// A button for each exile pile that holds a card while its graveyard's pile holds none, on a
/// layout that draws no exile pile.
#[must_use]
pub fn furniture(input: &HudIn<'_>) -> Option<Element> {
    if input.profile.data().table_style.show_optional_piles {
        return None;
    }
    // The view the table has played to, not the newest: until a script has played out, the
    // piles still hold what they held before it.
    let view = input.played?;
    let seats = input.sides().count();
    let focus = input.pager.map_or(Side::OPPONENT, |pager| pager.focus);
    let layout = input.profile.seated_layout(seats, focus);
    let shared = view.shared.is_some();
    let sides: Vec<Option<Side>> = if shared {
        vec![None]
    } else {
        (input.sides().filter(|&side| layout.shows(side)))
            .map(Some)
            .collect()
    };
    let target = input.profile.data().checks.target_points;
    let label = input.words.format(&Msg::hud_viewer_exile());
    let buttons: Vec<Element> = sides
        .into_iter()
        .filter(|&side| only_exile(view, side))
        .map(|side| {
            let anchor = side.map_or(layout.shared_piles[1], |side| layout.region(side).piles[1]);
            let name = input.words.format(&pile_title(side, ZoneName::Exile));
            let style = ButtonStyle::compact(ButtonTone::Secondary, ButtonWidth::Intrinsic);
            let mut open = button_styled(&label, style)
                .name(&name)
                .width(target)
                .min_width(target)
                .min_height(target)
                .on_press(Message::Open(Viewed::Pile(side, ZoneName::Exile)));
            // No wider than a pile, so the button covers no pile beside it. A longer
            // translation of the label breaks onto more lines rather than shrinking below the
            // smallest size a phone can read, and this type keeps each line, including the
            // English word at 150% type, inside the button.
            open.style.text = type_style::MENU_HINT;
            open.style.padding = [0.0; 4];
            open.anchor = Some(Anchor::Point(
                input.profile.window().size.screen(anchor),
                Vec2::splat(0.5),
            ));
            open
        })
        .collect();
    (!buttons.is_empty()).then(|| holder().name("exile").children(buttons))
}

fn only_exile(view: &PlayerView, side: Option<Side>) -> bool {
    // A card its holder may cast lies in a hand row, not in either pile (`in_hand_fan`).
    let lies_in = |zone| {
        pile_cards(view, side, zone).into_iter().any(|slot| {
            view.objects
                .iter()
                .any(|object| object.slot == slot && !in_hand_fan(object))
        })
    };
    lies_in(ZoneName::Exile) && !lies_in(ZoneName::Graveyard)
}
