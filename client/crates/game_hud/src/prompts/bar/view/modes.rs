//! Adapts the spell's modes and the profile's chooser space to the card chooser.

use kit_base::data::profiles::SlotName;
use kit_base::geometry::Rect;
use kit_base::pose::Curve;
use kit_base::tokens::{badge, color, ratio, size, space, type_style};
use kit_ui::element::{Align, Element, Justify, Shown, Timing, column, row, text};
use kit_ui::input::FaceSize;
use kit_ui::widgets::{
    button,
    card_chooser::{Choice, Grid, Panel},
};
use vellum_protocol::prompt::{ButtonId, ModeSelection, PromptView, Purpose};
use vellum_protocol::protocol::{Candidate, Counter, Side, Status};

use super::{Message, PromptSlots};
use crate::hud::HudIn;
use crate::hud::placement_scene::PlacementScene;
use crate::prompts::{bar_buttons, modal_selection, mode};

pub(super) fn view(
    prompt: &PromptView,
    asks: &str,
    slots: Option<&PromptSlots<'_>>,
    input: &HudIn<'_>,
) -> Element {
    let panel = panel(slots, input);
    let words = input.words;
    let choices = if let Some(selection) = modal_selection(prompt) {
        let labels: Vec<String> = (selection.options.iter())
            .map(|option| words.format(&option.label))
            .collect();
        let actions: Vec<_> = prompt
            .buttons
            .iter()
            .filter(|action| matches!(action.id, ButtonId::Confirm | ButtonId::Cancel))
            .map(|action| {
                slots.map_or_else(
                    || super::super::heading::action_button(action, words, false),
                    |slots| slots.button(action),
                )
            })
            .collect();
        if prompt.is(Purpose::RemoveCounterKind) {
            let lines = counter_choices(prompt, selection, input, slots, panel, &labels);
            return panel.view(
                asks,
                &words.format(&prompt.subtitle),
                with_actions(panel, lines, actions),
            );
        }
        let costs = mode_costs(selection);
        let choices: Vec<_> = selection
            .options
            .iter()
            .zip(&costs)
            .zip(&labels)
            .zip(&selection.picked)
            .zip(mode::modal_faces(prompt, selection, input))
            .map(|((((option, cost), label), picked), face)| {
                let room = mode::venture_card(prompt, option, input).and_then(|(_, room)| room);
                (
                    Choice {
                        label,
                        face: face.map(|face| Shown::Face(face, FaceSize::Full)),
                        enabled: option.candidate.is_some(),
                        badge: cost.as_deref().or(room),
                        // Arena lights only legal modes (krskVfn2v5Q 16:53.0).
                        ring: if (selection.range || option.additional_cost.is_some())
                            && *picked != 0
                        {
                            Some(color::GOLD)
                        } else if prompt.is(Purpose::Modes) && option.candidate.is_some() {
                            Some(color::CYAN)
                        } else {
                            None
                        },
                        // Every room of a dungeon shows the same card, so each option outlines
                        // its room on it.
                        mark: face
                            .zip(room)
                            .zip(input.faces)
                            .and_then(|((face, room), faces)| faces.room_area(face, room)),
                    },
                    option
                        .candidate
                        .map(|index| Message::Button(ButtonId::Option { index })),
                )
            })
            .collect();
        let grid = grid(input);
        // A range marks the selected faces in place. Only sequential picks need a
        // second row of thumbnails, which can include repeats.
        let picks = (!selection.range && prompt.count.unwrap_or(1) > 1)
            .then_some(selection.picked.as_slice());
        if let Some(slots) =
            slots.filter(|slots| picks.is_none() && lists_words(&choices, slots, &panel, grid))
        {
            let lines = panel.text_choices(choices.iter().map(|(choice, action)| {
                let mut line = slots.sized(button(choice.label).enabled(choice.enabled));
                if let Some(action) = action {
                    line = line.on_press(*action);
                }
                (line, choice.label, choice.enabled)
            }));
            return panel.view(
                asks,
                &words.format(&prompt.subtitle),
                with_actions(panel, lines, actions),
            );
        }
        panel.face_choices(&choices, picks, grid, actions)
    } else {
        let slots = slots.expect("the original text chooser uses a compact profile");
        let labels: Vec<String> = bar_buttons(prompt)
            .map(|b| words.format(&b.label))
            .collect();
        panel.text_choices(
            (bar_buttons(prompt).zip(&labels))
                .map(|(b, label)| (slots.button(b), label.as_str(), b.enabled)),
        )
    };
    panel.view(asks, &words.format(&prompt.subtitle), choices)
}

fn grid(input: &HudIn<'_>) -> Grid {
    let tray = input.profile.tray();
    let hover = if input.profile.data().table.banded.is_some() {
        1.0
    } else {
        ratio::WAY_HOVER_SCALE
    };
    Grid {
        aspect: tray.card.height / tray.card.width,
        min_width: input.profile.data().checks.target_points,
        max_width: tray.most,
        hover: (
            hover,
            Timing::new(input.data.flat.way_hover_ms, 0.0, Curve::EASE),
        ),
    }
}

fn with_actions(panel: Panel, lines: Element, actions: Vec<Element>) -> Element {
    column()
        .gap(panel.gap)
        .align_items(Align::Stretch)
        .min_height(0.0)
        .shrink(1.0)
        .child(lines)
        .children((!actions.is_empty()).then(|| {
            row()
                .gap(panel.gap)
                .justify_content(Justify::Center)
                .children(actions)
        }))
}

/// Counter kinds use the scrollable chooser. Show the count still on the permanent
/// above each name, even on a phone where a card-sized tile cannot fit the words.
fn counter_choices(
    prompt: &PromptView,
    selection: &ModeSelection,
    input: &HudIn<'_>,
    slots: Option<&PromptSlots<'_>>,
    panel: Panel,
    labels: &[String],
) -> Element {
    panel.text_choices(selection.options.iter().zip(labels).map(|(option, label)| {
        let mut line = button(label);
        if let Some(slots) = slots {
            line = slots.sized(line);
        }
        if let Some(index) = option.candidate {
            line = line.on_press(Message::Button(ButtonId::Option { index }));
            if let Some(disc) = counter_badge(prompt, input, index) {
                line = line.child(
                    row()
                        .justify_content(Justify::Center)
                        .passes(true)
                        .child(disc),
                );
            }
        }
        (line, label.as_str(), option.candidate.is_some())
    }))
}

fn counter_badge(prompt: &PromptView, input: &HudIn<'_>, index: u16) -> Option<Element> {
    let view = input.view?;
    let Status::Deciding { decision } = &view.status else {
        return None;
    };
    let Candidate::Number { n } = decision.candidates.get(usize::from(index))?.option else {
        return None;
    };
    let kind = Counter::from_index(n)?;
    let slot = *prompt.about.first()?;
    let source = view.objects.iter().find(|object| object.slot == slot)?;
    let count = source.counters.iter().find(|c| c.kind == kind)?.count;
    let (label, ink) = match kind {
        Counter::PlusOne => (format!("+{count}"), color::STAT_UP),
        Counter::MinusOne => (format!("−{count}"), color::STAT_DOWN),
        _ => (count.to_string(), badge::COUNTER_DISC_INK),
    };
    Some(
        text(&label)
            .style(type_style::POOL_COUNT)
            .color(ink)
            .background(badge::COUNTER_DISC)
            .border((badge::COUNTER_DISC_RIM, 1.0))
            .radius(size::PLAYER_COUNTER_RADIUS)
            .min_width(size::PLAYER_COUNTER_WIDTH)
            .text_align(kit_ui::element::TextAlign::Center)
            .padding(space::S)
            .passes(true),
    )
}

/// Each mode's additional cost as its badge reads. A spree mode's cost reads "+ {1}{U}" above
/// its face (`iRr-GeSF0lI 24:13.0`).
fn mode_costs(selection: &ModeSelection) -> Vec<Option<String>> {
    (selection.options.iter())
        .map(|option| {
            let cost = option.additional_cost.as_deref()?;
            Some(if selection.spree.is_some() {
                format!("+ {cost}")
            } else {
                cost.to_owned()
            })
        })
        .collect()
}

/// Whether the phone lists `choices` as the text chooser does, each as wide as its column and
/// as tall as its words. Choices without a face, such as learn's actions, are only words, and a
/// card-shaped tile on a short phone window shrinks to the 40-point press target, too narrow
/// for a line of words. So are faces whose badges, such as a dungeon's room names, would shrink
/// under the least text size the checks allow.
fn lists_words<T>(
    choices: &[(Choice<'_>, T)],
    slots: &PromptSlots<'_>,
    panel: &Panel,
    grid: Grid,
) -> bool {
    if (choices.iter()).all(|(choice, _)| choice.face.is_none() && choice.badge.is_none()) {
        return true;
    }
    let width = panel.face_width(choices.len(), false, grid, true);
    choices.iter().any(|(choice, _)| {
        choice.badge.is_some_and(|badge| {
            slots.metrics.text_width(badge, slots.text_points) + 2.0 * space::S > width
        })
    })
}

fn panel(slots: Option<&PromptSlots<'_>>, input: &HudIn<'_>) -> Panel {
    let window = input.window.size;
    let landscape = window.width > window.height;
    let Some(slots) = slots else {
        let tray = input.profile.tray();
        let (mut area, scale) = tray.on_window(window);
        area.height += size::BUTTON_HEIGHT;
        if let Some(steps) = crate::hud::steps::bounds(Side::YOU, input.profile) {
            area.height = area.height.min((steps.y - space::S - area.y).max(0.0));
        }
        // The viewer's incoming combat damage badge stands on the upper rim of their orb, and
        // its text grows upward when larger, so while it shows the panel ends above a badge's
        // height over the orb's top.
        if input
            .view
            .is_some_and(|view| game_play::hud::counts::incoming(view, Side::YOU).is_some())
        {
            let clear = crate::hud::players::incoming_clear_top(input.profile, input.data);
            area.height = area.height.min((clear - space::S - area.y).max(0.0));
        }
        area = crate::prompts::clear_of_log(area, input.log_panel);
        return Panel {
            area,
            landscape,
            gap: tray.gap * scale,
            title_size: type_style::TITLE.size,
            subtitle_size: None,
            font_scale: input.font_scale,
            button_height: size::BUTTON_HEIGHT,
        };
    };
    let gap = slots.metrics.gap;
    let area = slots.clearance;
    // The phone's Phase button sits at the top edge of the play area. At enlarged font scales,
    // use the full vertical room below the opponent's strip/orb and keep the panel left of Phase.
    let phase = input.profile.slot(SlotName::PhaseIcon);
    let enlarged = input.font_scale > 1.0 && !landscape;
    let opponent_bottom = input
        .profile
        .slot(SlotName::PlayerOpponent)
        .map_or(area.y, |opponent| {
            let strip = opponent.rect.y + opponent.rect.height;
            let orb = crate::hud::players::face_centre(Side::OPPONENT, input.profile).y
                + kit_ui::widgets::card_chooser::line_height(
                    input.profile.data().play.life.text.style(),
                ) / 2.0;
            strip.max(orb)
        });
    let top = if enlarged {
        area.y.max(opponent_bottom)
    } else {
        phase.map_or(area.y, |phase| area.y.max(phase.rect.y + phase.rect.height))
    } + gap;
    let bottom = slots
        .scene
        .and_then(PlacementScene::viewer_controls_bounds)
        .map_or(area.y + area.height, |orb| orb.y.min(area.y + area.height))
        - gap;
    let (start, end) = if landscape {
        slots.middle_room()
    } else {
        (area.x, area.x + area.width)
    };
    let left = start.max(area.x + gap);
    let mut right = end.min(area.x + area.width - gap);
    if enlarged && let Some(phase) = phase {
        right = right.min(phase.rect.x - gap);
    }
    let width = if landscape {
        right - left
    } else {
        (right - left).min(size::DOCK_MAX_WIDTH)
    };
    let subtitle_size = enlarged.then(|| {
        (type_style::BODY.size * slots.metrics.pill_text / type_style::TITLE.size)
            .max(slots.text_points)
    });
    Panel {
        area: Rect {
            x: f32::midpoint(left, right) - width / 2.0,
            y: top,
            width,
            height: (bottom - top).max(0.0),
        },
        landscape,
        gap,
        title_size: slots.metrics.pill_text,
        subtitle_size,
        font_scale: input.font_scale,
        button_height: slots.dock.height,
    }
}
