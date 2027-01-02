//! Prompts whose question is written across the middle of the table on the desktop, with their
//! buttons in the bottom-right dock: hand-pick prompts (`3SEgIYXJgdQ 40:41.5`, `sybcO8S7x6A 26:34.5`,
//! `nBj2ikeYCtk 17:02.5`, `5UHzpVvUkfI 41:56.5`, `3sEoP_s4DQE 39:01.5`) and table yes/no questions
//! that hold no cards up (`AhTcvQ-lQQQ 2:04`, `XQi0k3X_Zu0 17:12`, `UrGalw_f35w 57:17.0`). A pick from
//! cards revealed in a browser puts its heading above the fan and its buttons below it.

use glam::{Vec2, Vec3};
use vellum_protocol::PlayerView;
use vellum_protocol::prompt::{ButtonId, PromptButton, PromptView, Purpose, ShapeBody};
use vellum_protocol::protocol::{Side, ZoneName};
use vellum_protocol::script::Subject;

use super::view::{subtitle, turn_action};
use super::{Controls, Message, captioned_dock, dock_sized};
use crate::hud::placement_scene::{Group, rect};
use crate::hud::{HudIn, players::face_centre};
use crate::prompts::{bar_buttons, modal_selection};
use game_table::words::Words;
use kit_base::data::profiles::{Heading, SlotName};
use kit_base::geometry::Rect;
use kit_base::tokens::{color, gradient, shadow, size, space, type_style};
use kit_text::text::TypeStyle;
use kit_ui::element::{
    Align, Anchor, Element, Justify, LayerDepth, TextAlign, column, holder, row, text,
};
use kit_ui::layout::{DOCK_BOTTOM, DOCK_RIGHT};
use kit_ui::widgets::screen::centered_sections;
use kit_ui::widgets::{button, primary};

/// A desktop browser (scry, surveil or graveyard exile cost) frames its tray with a centered
/// heading and subtitle above, and its action buttons centered below (`E5Hzcz9AWLk 9:03.0`,
/// `2VW6ZzmS8U4 12:47.5`, `9-iWvWANENU 34:25.7`, `T83EnnSBzLA 8:58.1`).
pub(super) fn browser(prompt: &PromptView, asks: &str, input: &HudIn) -> Element {
    let window = input.window;
    let (tray, _) = input.profile.tray().on_window(window.size);
    let center = tray.x + tray.width / 2.0;
    let heading_fraction = 0.04; // scene-literals: 0.04 keeps the heading above the opposing orb and phase stops.
    let done_fraction = 0.85; // scene-literals: 0.85 button fraction at 2VW6ZzmS8U4 12:47.5.
    let (top, title, body) = fit_heading_above_opponent(prompt, input, |height| {
        window.size.height * heading_fraction - height / 2.0
    });
    // Match the tray's width and fit each line to it. A wrapped subtitle can cover the
    // opponent's phase stops, even when the heading itself clears the top of the window.
    let width = tray.width.max(size::BUTTON_WIDTH);
    let fit_line = |line: Element| line.width(width).fit(true);
    let bottom =
        (window.size.height * done_fraction).min(window.size.height - window.safe_area.bottom);
    let mut words = column()
        .align_items(Align::Center)
        .width(width)
        .child(fit_line(
            text(asks).style(title).text_align(TextAlign::Center),
        ))
        .children(subtitle(prompt, input.words, body.size).map(fit_line))
        .passes(true);
    words.anchor = Some(Anchor::Point(Vec2::new(center, top), Vec2::new(0.5, 0.0)));
    let mut buttons: Vec<&PromptButton> = bar_buttons(prompt).collect();
    buttons.sort_by_key(|b| b.id != ButtonId::Confirm);
    let mut actions = match buttons.as_slice() {
        [] => None,
        [only] => Some(dock_sized(action_button(only, input.words, true))),
        many => Some(
            row()
                .gap(space::M)
                .children(many.iter().map(|b| action_button(b, input.words, false))),
        ),
    };
    if let Some(bar) = &mut actions {
        bar.anchor = Some(Anchor::Point(Vec2::new(center, bottom), Vec2::splat(0.5)));
    }
    holder().name(super::NAME).child(words).children(actions)
}

pub(in crate::prompts) fn action_button(
    b: &PromptButton,
    words: &Words,
    force_primary: bool,
) -> Element {
    let widget = if force_primary || b.primary {
        primary
    } else {
        button
    };
    widget(&words.format(&b.label))
        .enabled(b.enabled)
        .on_press(Message::Button(b.id))
}

/// The desktop dock's primary action, its caption, and the optional Pass On control.
pub(super) fn dock_forward(
    forward: &PromptButton,
    pass_on: Option<&PromptButton>,
    input: &HudIn,
) -> Element {
    let pass_on_label = pass_on.map(|button| input.words.format(&button.label));
    turn_action(
        dock_sized(action_button(forward, input.words, true)),
        pass_on.zip(pass_on_label.as_deref()),
        &input.words.format(&forward.caption),
    )
    .children(
        pass_on
            .zip(pass_on_label.as_deref())
            .filter(|(button, _)| button.enabled)
            .map(|(_, label)| kit_ui::widgets::tooltip(label, label, input.data.flat.tooltip)),
    )
}

pub(super) fn candidate_button(
    b: &crate::prompts::candidates::CandidateButton,
    force_primary: bool,
) -> Element {
    let widget = if force_primary || b.primary {
        primary
    } else {
        button
    };
    widget(&b.label).on_press(b.message)
}

pub(super) fn candidate_dock(
    candidates: &[crate::prompts::candidates::CandidateButton],
    title: Option<Element>,
    subtitle: Option<Element>,
    controls: Option<super::Controls>,
    input: &HudIn,
) -> Element {
    let forward = candidates.iter().find(|b| b.primary);
    let others = candidates
        .iter()
        .filter(|b| !b.primary)
        .rev()
        .map(|b| super::dock_sized(candidate_button(b, false)));
    let rows = (candidates.len(), title.is_some());
    let dock =
        super::question::bar_column(input)
            .children(title)
            .children(subtitle)
            .children(others)
            .children(controls.map(|controls| controls.element))
            .children(forward.map(|b| {
                super::turn_action(super::dock_sized(candidate_button(b, true)), None, "")
            }));
    super::question::scale_short_dock_clear(dock, input.profile, rows, input)
}

/// Crew and similar instructions stand between the creature rows, as they do during crew in
/// Arena (`RwKoGGUmw2k` at 23:07.5). Mana payment titles stay with Auto Pay in the dock.
pub(super) fn payment(prompt: &PromptView, asks: &str, input: &HudIn) -> Option<Element> {
    if asks.is_empty() || prompt.is(Purpose::Mana) {
        return None;
    }
    let heading = input.profile.data().hud.heading?;
    // The energy question is centred between the creature rows (Ho50lkx10Zc 14:48.0).
    // Only the stepper sits under the spell. There is no payment panel to clear.
    if prompt.is(Purpose::PayAnyCounters) {
        return Some(line(asks, prompt, input, heading, None));
    }
    if !matches!(prompt.body, ShapeBody::Pay { .. }) {
        return None;
    }
    let (window, layout) = (input.window, input.profile.layout());
    let camera = layout.fit(window);
    let right = layout
        .stack_reservation(&camera)
        .map(|(left, _)| left.x - space::M);
    Some(line(asks, prompt, input, heading, right))
}

/// Whether `prompt`'s words go in the heading centred across the table rather than in the dock:
/// a pick from the viewer's hand, the object to behold wherever it lies (`g_Oit-lEcs4` 12:08.0,
/// 20:49.0), or a choice between permanents for the legend rule or empower Jace.
/// Arena writes the legend rule's question over the table's dark
/// band (`krskVfn2v5Q 27:53.0`), though the permanents it picks lie on the battlefield; in the
/// dock its lines stood over the hand with nothing behind them. It writes the question of forage
/// there too (`yL8aHeztXdY 27:08.7`), and that of a spell's additional cost, which has no chooser
/// of cards (`g_Oit-lEcs4` 12:05.5). A return cost uses the same heading with Cancel above
/// Submit while the player picks an attacker (`0VsYGs88NXA` 27:54.5).
pub(super) fn over_table(prompt: &PromptView, view: Option<&PlayerView>) -> bool {
    matches!(
        prompt.purpose,
        Purpose::LegendRule
            | Purpose::EmpowerJace
            | Purpose::ChoosePlayer
            | Purpose::AssistHelper
            | Purpose::Forage
            | Purpose::ForageCost
            | Purpose::Behold
            | Purpose::MayPayEither
            | Purpose::ReturnToHandCost
    ) || targets_on_table(prompt)
        || crate::prompts::separates_permanents(prompt)
        || (prompt.is(Purpose::CostChoice) && modal_selection(prompt).is_none())
        || view.is_some_and(|view| picks_in_hand(prompt, view))
}

/// Whether every card `prompt` marks lies in the viewer's own hand, with at least one marked,
/// while it holds no cards up. Priority marks the cards the player may play, and the cards put
/// on the bottom after a mulligan and those an opening hand acts with are picked on the
/// opening's own screen, so none of these counts.
pub(super) fn picks_in_hand(prompt: &PromptView, view: &PlayerView) -> bool {
    let ShapeBody::Pick { tray, .. } = &prompt.body else {
        return false;
    };
    if !tray.is_empty()
        || prompt.marks.is_empty()
        || prompt.is(Purpose::Priority)
        || prompt.is(Purpose::PutOnBottom)
        || prompt.is(Purpose::OpeningHand)
    {
        return false;
    }
    prompt.marks.iter().all(|marked| {
        matches!(marked.on, Subject::Object { slot } if view.objects.iter().any(|o| {
            o.slot == slot && o.zone == ZoneName::Hand && o.owner == Side::YOU
        }))
    })
}

/// Whether `prompt` picks targets where they lie, not in a tray of cards held up. A choice
/// answered by word buttons has another body and keeps its question over them in the dock.
fn targets_on_table(prompt: &PromptView) -> bool {
    matches!(
        prompt.purpose,
        Purpose::Target | Purpose::Retarget | Purpose::ChangeTarget
    ) && matches!(prompt.body, ShapeBody::Pick { .. })
        && !crate::prompts::holds_up(prompt)
}

/// Prompt bar with a centered table heading and bottom-right button dock (Submit or primary at
/// the foot, other buttons stacked above it).
pub(super) fn bar(
    prompt: &PromptView,
    asks: &str,
    input: &HudIn,
    controls: Option<Controls>,
    heading: Heading,
) -> Element {
    let buttons: Vec<&PromptButton> = bar_buttons(prompt).collect();
    let foot = buttons
        .iter()
        .copied()
        .find(|b| b.id == ButtonId::Confirm)
        .or_else(|| buttons.iter().copied().find(|b| b.primary));
    let face = |b: &PromptButton| dock_sized(action_button(b, input.words, false));
    let mut others: Vec<Element> = buttons
        .iter()
        .copied()
        .filter(|b| foot.is_none_or(|f| f.id != b.id))
        .rev()
        .map(face)
        .collect();
    // The ways to pay read down in the order the card gives them, with Decline last
    // (`KjeB9GiU-3c 1:02:17.7`).
    if prompt.is(Purpose::MayPayEither) {
        others.reverse();
    }
    let mut dock = captioned_dock()
        .children(others)
        .children(controls.map(|controls| controls.element))
        .children(foot.map(|foot| {
            let caption = input.words.format(&foot.caption);
            turn_action(face(foot), None, &caption)
        }));
    dock.anchor = Some(Anchor::Point(dock_corner(input), Vec2::ONE));
    // On a short window the buttons at full size covered the permanents at the right of the
    // viewer's back row, such as the Food that the question of forage takes.
    let dock = super::question::scale_short_dock(dock, input.profile);
    holder()
        .name(super::NAME)
        .children((!asks.is_empty()).then(|| line(asks, prompt, input, heading, None)))
        .child(dock)
}

fn dock_corner(input: &HudIn) -> Vec2 {
    input.profile.slot(SlotName::PromptBar).map_or_else(
        || {
            Vec2::new(
                input.window.size.width - input.window.safe_area.right - DOCK_RIGHT,
                input.window.size.height - input.window.safe_area.bottom - DOCK_BOTTOM,
            )
        },
        |s| Vec2::new(s.rect.right(), s.rect.bottom()),
    )
}

/// The box of the front card or ability on the stack, or of the one resolving, where the
/// profile anchors the stack to the window. `None` while there is neither.
pub(in crate::prompts) fn front_of_stack(input: &HudIn) -> Option<Rect> {
    [input.view, input.played]
        .into_iter()
        .flatten()
        .any(|view| view.stack_with_resolving().next().is_some())
        .then_some(())?;
    let layout = input.profile.layout();
    let (low, high) = layout.stack_front(&layout.fit(input.window))?;
    Some(rect(low.x, low.y, high.x - low.x, high.y - low.y))
}

/// The heading: what the prompt asks, `asks`, centred on the line across the middle of the
/// table, over a soft dark band, with the prompt's subtitle under it where it has one. It lets
/// the pointer through, so it never covers a card the prompt picks.
fn line(
    asks: &str,
    prompt: &PromptView,
    input: &HudIn,
    heading: Heading,
    right: Option<f32>,
) -> Element {
    let window = input.profile.window();
    let safe_left = window.safe_area.left;
    let top = window.safe_area.top;
    let (width, height) = (
        window.size.width - safe_left - window.safe_area.right,
        window.size.height - top - window.safe_area.bottom,
    );
    let safe_right = safe_left + width;
    let style = TypeStyle {
        size: heading.text * height,
        ..type_style::TITLE
    };
    // The gap between the two players' creature rows, projected with the camera that places the
    // cards, so that a one-line question covers neither row's power and toughness.
    let band_y = input
        .profile
        .layout()
        .fit(input.window)
        .to_screen(Vec3::ZERO)
        .y;
    let half = (heading.band * height / 2.0).max(style.size * style.line_height) + space::S;
    let meets_band =
        |panel: kit_base::geometry::Rect| panel.y < band_y + half && panel.bottom() > band_y - half;
    let log_right = input.log_open.then(|| {
        let shared = input.view.is_some_and(|view| view.shared.is_some());
        match crate::hud::log::Layout::for_table(input.profile, input.window, true, shared) {
            Some(crate::hud::log::Layout::Column { panel, .. }) => {
                meets_band(panel).then_some(panel.right() + space::M)
            }
            _ => None,
        }
    });
    let stack_left = front_of_stack(input)
        .filter(|card| meets_band(*card))
        .map(|card| card.x - space::M);
    let (left, right) = heading_span(
        safe_left,
        safe_right,
        log_right.flatten(),
        input.inspector_panel.filter(|p| meets_band(*p)),
        stack_left,
        right,
    );
    let band_width = (heading.width * width).min((right - left).max(0.0));
    // When the band fills the gap between the inspector and the stack, rounding can put
    // the rightmost centre just left of the leftmost one.
    let first = left + band_width / 2.0;
    let last = (right - band_width / 2.0).max(first);
    let centre = (safe_left + width / 2.0).clamp(first, last);
    // The band may fade out under the stack, but its words wrap before they reach a card there.
    let words_width = stack_left
        .map(|left| 2.0 * (left - centre))
        .filter(|width| *width >= size::BUTTON_WIDTH)
        .map_or(band_width, |width| width.min(band_width));
    let mut words = text(asks)
        .style(style)
        .color(color::QUESTION_TITLE)
        .text_align(TextAlign::Center)
        .drop_shadow(shadow::QUESTION_TITLE.to_vec())
        .passes(true);
    words.style.max_width = Some(words_width);
    let below = subtitle(
        prompt,
        input.words,
        style.size * type_style::BODY.size / type_style::TITLE.size,
    )
    .map(|mut below| {
        below.style.max_width = Some(words_width);
        below
    });
    let mut band = column()
        .name("prompt heading")
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .width(band_width)
        .min_height(heading.band * height)
        // The band's fade reaches zero at its edge, so pad it past the text. Without the padding
        // a heading that wraps to two lines (the legend rule prompt) sits where the band is
        // already thin, and its words show over the bare table.
        .padding(style.size)
        .background_image(vec![gradient::PROMPT_HEADING_BAND])
        .child(words)
        .children(below)
        .passes(true);
    band.anchor = Some(Anchor::Point(Vec2::new(centre, band_y), Vec2::splat(0.5)));
    band
}

/// The highest point of the phase stops of `side`, the two rows of toggles above and below its
/// life total. The slider under a scrolling fan must end above the stops of the player's own side.
pub(in crate::prompts) fn stops_top(side: Side, input: &HudIn) -> f32 {
    face_centre(side, input.profile).y - size::STEP - size::STEP_ROW_GAP / 2.0
}

/// The highest point of the opponent's orb HUD (orb bezel, phase stops or life total), which a
/// desktop browser or reveal heading must stay above.
fn opponent_hud_top(input: &HudIn) -> f32 {
    let face_y = face_centre(Side::OPPONENT, input.profile).y;
    let stops_top = stops_top(Side::OPPONENT, input);
    let life = input.profile.data().play.life.text.style();
    let life_top = face_y - life.size * life.line_height * input.font_scale / 2.0;
    let orb_top = face_y
        - (size::ORB_HEIGHT / 2.0 + size::ORB_BEZEL) * input.profile.data().play.life.orb_scale;
    stops_top.min(life_top).min(orb_top)
}

/// Places a desktop browser or reveal heading above `opponent_hud_top`, scaling its title and
/// subtitle together when `font_scale` makes them taller than the strip above the opponent HUD.
pub(in crate::prompts) fn fit_heading_above_opponent(
    prompt: &PromptView,
    input: &HudIn,
    preferred_top: impl FnOnce(f32) -> f32,
) -> (f32, TypeStyle, TypeStyle) {
    let mut title = type_style::TITLE;
    let mut body = type_style::BODY;
    let heading_height = (title.size * title.line_height
        + if prompt.subtitle.is_empty() {
            0.0
        } else {
            body.size * body.line_height
        })
        * input.font_scale;
    let min_top = input.window.safe_area.top + space::S;
    let ceiling = opponent_hud_top(input) - space::S;
    let mut top = preferred_top(heading_height).max(min_top);
    if top + heading_height > ceiling {
        top = (ceiling - heading_height).max(min_top);
        let scale = ((ceiling - top) / heading_height).clamp(f32::EPSILON, 1.0);
        title.size *= scale;
        body.size *= scale;
    }
    (top, title, body)
}

/// The desktop reveal browser puts its heading above the fan and its actions below it
/// (`krskVfn2v5Q` 23:46.5, `FGsR_FGChOU` 37:08.0).
pub(super) fn reveal_bar(prompt: &PromptView, asks: &str, input: &HudIn) -> Element {
    let (top, title, body) =
        fit_heading_above_opponent(prompt, input, |_| input.window.safe_area.top + space::L);
    let heading = column()
        .align_items(Align::Center)
        .child(text(asks).style(title).passes(true))
        .children(subtitle(prompt, input.words, body.size));
    let actions = row()
        .gap(space::M)
        .children(bar_buttons(prompt).map(|b| action_button(b, input.words, false)));
    let stops_bottom =
        face_centre(Side::YOU, input.profile).y + size::STEP + size::STEP_ROW_GAP / 2.0;
    let [heading, mut actions] = centered_sections(
        input.window.size,
        (top, stops_bottom + space::S),
        heading,
        actions,
    );
    // A look that takes up to several cards counts the picks in the lower-right
    // dock (nBj2ikeYCtk 0:06.5, 4:02.5). Other browsers center the controls, or
    // stack them in that dock when a crowded hand rises under the centered row
    // (the viewer's phase stops leave no room to raise the buttons above it).
    let look_docked = prompt.is(Purpose::Look)
        && matches!(prompt.body, ShapeBody::Pick { least: 0, most, .. } if most > 1);
    let covers_hand = !look_docked
        && input.placement_scene.is_some_and(|scene| {
            let Some(Anchor::Point(point, _)) = actions.anchor else {
                return false;
            };
            let bottom = point.y + size::BUTTON_HEIGHT / 2.0;
            scene
                .group(Group::Hand)
                .into_iter()
                .any(|card| card.y - space::S < bottom)
        });
    if look_docked {
        actions.anchor = Some(Anchor::Point(dock_corner(input), Vec2::ONE));
    } else if covers_hand {
        let buttons: Vec<&PromptButton> = bar_buttons(prompt).collect();
        let foot = buttons
            .iter()
            .copied()
            .find(|b| b.id == ButtonId::Confirm)
            .or_else(|| buttons.iter().copied().find(|b| b.primary));
        let face = |b: &PromptButton| dock_sized(action_button(b, input.words, false));
        let others: Vec<Element> = buttons
            .iter()
            .copied()
            .filter(|b| foot.is_none_or(|f| f.id != b.id))
            .rev()
            .map(face)
            .collect();
        let mut dock = captioned_dock().children(others).children(foot.map(face));
        dock.anchor = Some(Anchor::Point(dock_corner(input), Vec2::ONE));
        actions = dock;
    }
    // The prompt inserts its shade into this holder. Leave the shade below the HUD.
    holder()
        .name(super::NAME)
        .children([heading, actions].map(|mut section| {
            section.layer_depth = LayerDepth::AboveCards;
            section
        }))
}

/// Horizontal `(left, right)` bounds of the prompt heading band after keeping clear of the
/// open log, the card inspector, and the front card on the stack.
///
/// An inspector panel whose left edge is left of centre can still reach close enough to the
/// stack that less than a button's width remains on its right. When the right side is too
/// narrow and the left side is wider, place the heading left of the inspector so clamping to
/// `size::BUTTON_WIDTH` does not push the band onto the stack card.
fn heading_span(
    safe_left: f32,
    safe_right: f32,
    log_right: Option<f32>,
    inspector: Option<Rect>,
    stack_left: Option<f32>,
    right: Option<f32>,
) -> (f32, f32) {
    let width = safe_right - safe_left;
    let log_edge = log_right.unwrap_or(safe_left);
    let (inspector_left, inspector_right) = match inspector {
        Some(panel) => {
            let right_limit = right
                .into_iter()
                .chain(stack_left)
                .fold(safe_right, f32::min);
            let left_room = panel.x - space::M - log_edge;
            let right_room = right_limit - (panel.right() + space::M);
            if panel.x < safe_left + width / 2.0
                && (right_room >= size::BUTTON_WIDTH || right_room >= left_room)
            {
                (Some(panel.right() + space::M), None)
            } else {
                (None, Some(panel.x - space::M))
            }
        }
        None => (None, None),
    };
    let left = log_right
        .into_iter()
        .chain(inspector_left)
        .fold(safe_left, f32::max)
        .min(safe_right - size::BUTTON_WIDTH.min(width));
    // Beside a panel on the left the band has no room to centre, so it ends at the stack.
    let right = right
        .into_iter()
        .chain(inspector_right)
        .chain(stack_left.filter(|_| left > safe_left))
        .fold(safe_right, f32::min)
        .clamp((left + size::BUTTON_WIDTH).min(safe_right), safe_right);
    (left, right)
}

#[cfg(test)]
mod tests {
    use super::heading_span;
    use crate::hud::placement_scene::rect;
    use kit_base::tokens::space;

    #[test]
    fn heading_moves_left_of_inspector_when_stack_leaves_too_little_room_on_right() {
        let stack_left = 1183.0 - space::M;
        let inspector = rect(710.0, 200.0, 360.0, 420.0);
        let (left, right) =
            heading_span(0.0, 1440.0, None, Some(inspector), Some(stack_left), None);
        assert_eq!(left, 0.0);
        assert_eq!(right, inspector.x - space::M);
        assert!(right <= stack_left);
    }

    #[test]
    fn heading_stays_right_of_inspector_when_right_side_fits_a_button() {
        let stack_left = 1183.0 - space::M;
        let inspector = rect(100.0, 200.0, 300.0, 420.0);
        let (left, right) =
            heading_span(0.0, 1440.0, None, Some(inspector), Some(stack_left), None);
        assert_eq!(left, inspector.right() + space::M);
        assert_eq!(right, stack_left);
    }
}
