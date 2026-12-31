//! Adapts the spell's modes and the profile's chooser space to the card chooser.

use std::borrow::Cow;

use kit_base::data::profiles::SlotName;
use kit_base::geometry::Rect;
use kit_base::pose::Curve;
use kit_base::tokens::{badge, color, ratio, size, space, type_style};
use kit_ui::element::{
    Align, Element, Justify, LayerDepth, Shown, Span, Timing, column, row, text,
};
use kit_ui::input::FaceSize;
use kit_ui::widgets::{
    button,
    card_chooser::{Choice, Grid, Panel, Picks, captions, ringed, told_apart},
    list,
};
use vellum_messages::Msg;
use vellum_protocol::prompt::{
    ButtonId, ModeOption, ModeSelection, PromptButton, PromptView, Purpose,
};
use vellum_protocol::protocol::{Candidate, Counter, Side, Status};
use vellum_protocol::script::Subject;

use super::super::browser::place;
use super::super::side_name;
use super::{Message, PromptSlots};
use crate::hud::HudIn;
use crate::hud::placement_scene::PlacementScene;
use crate::prompts::{bar_buttons, catalog, has_browser, modal_selection, mode};

pub(super) fn view(
    prompt: &PromptView,
    asks: &str,
    slots: Option<&PromptSlots<'_>>,
    input: &HudIn<'_>,
) -> Element {
    let shared = modal_selection(prompt).and_then(|selection| selection.shared.as_deref());
    let panel = panel(prompt, slots, input).noting(shared);
    let words = input.words;
    let choices = if let Some(selection) = modal_selection(prompt) {
        let labels: Vec<String> = (selection.options.iter())
            .map(|option| option_label(option, input))
            .collect();
        if let Some(lines) = word_choices(prompt, selection, &labels, panel, slots.is_some()) {
            return panel.view(asks, &words.format(&prompt.subtitle), shared, lines);
        }
        let actions: Vec<_> = prompt
            .buttons
            .iter()
            .filter(|action| matches!(action.id, ButtonId::Confirm | ButtonId::Cancel))
            .map(|action| chooser_action(action, selection, input, slots))
            .collect();
        if prompt.is(Purpose::RemoveCounterKind) || prompt.is(Purpose::AddCounterKind) {
            let lines = counter_choices(prompt, selection, input, slots, panel, &labels);
            return panel.view(
                asks,
                &words.format(&prompt.subtitle),
                shared,
                with_actions(panel, lines, actions),
            );
        }
        let costs = mode_costs(selection);
        let left = selection.pawprints_left();
        let choices: Vec<_> = selection
            .options
            .iter()
            .zip(&costs)
            .zip(&labels)
            .zip(&selection.picked)
            .zip(mode::modal_faces(prompt, selection, input))
            .enumerate()
            .map(|(mode, ((((option, cost), label), picked), face))| {
                // A mode that costs more pawprints than are left is dimmed as one with no legal
                // target is (sPb-ekv9d1c 1:12:43.0).
                let open = option
                    .candidate
                    .filter(|_| left.is_none_or(|left| option.pawprints.unwrap_or(0) <= left))
                    // So is one more than the caster can pay escalate's cost for.
                    .filter(|_| !selection.range || selection.toggles(mode));
                let room = mode::venture_card(prompt, option, input).and_then(|(_, room)| room);
                (
                    Choice {
                        label,
                        face: face.map(|face| Shown::Face(face, FaceSize::Full)),
                        enabled: open.is_some(),
                        badge: cost.as_deref().or(room),
                        bare_badge: option.pawprints.is_some(),
                        // Arena writes an anchor word above its face, whose text begins with it
                        // (`nvFECVD1Sfg` 56:10.0). A chapter's symbol stands there the same way.
                        name: if prompt.is(Purpose::Anchor) || prompt.is(Purpose::ReadAhead) {
                            label.split_once(" \u{2014} ").map(|(word, _)| word)
                        } else {
                            option.name.as_deref().filter(|_| cost.is_some())
                        },
                        ring: if (selection.range || option.additional_cost.is_some())
                            && *picked != 0
                        {
                            Some(color::GOLD)
                        } else if lights_legal(prompt.purpose) && open.is_some() {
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
                        corner: None,
                    },
                    open.map(|index| Message::Button(ButtonId::Option { index })),
                )
            })
            .collect();
        let grid = grid(input);
        // A range marks the selected faces in place. Only sequential picks need a
        // second row of thumbnails, which can include repeats.
        let take_back = take_back(selection);
        let picks = (selection.budget.is_some()
            || !selection.range && prompt.count.unwrap_or(1) > 1)
            .then_some(Picks {
                counts: &selection.picked,
                take_back: take_back.as_deref(),
                most: selection.budget.unwrap_or(0),
            });
        if let Some(slots) =
            slots.filter(|slots| picks.is_none() && lists_words(&choices, slots, &panel, grid))
        {
            let lines = listed_choices(panel, &choices, slots, actions);
            return panel.view(asks, &words.format(&prompt.subtitle), shared, lines);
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
    panel.view(asks, &words.format(&prompt.subtitle), shared, choices)
}

/// What `option`'s button says. A direction is followed by the player it names, since a touch
/// screen has no focus to light that player's portrait.
fn option_label(option: &ModeOption, input: &HudIn<'_>) -> String {
    let label = input.words.format(&option.label);
    let Some(side) = option.player else {
        return label;
    };
    let player = match input.room.player_name(side) {
        Some(name) => name.to_owned(),
        None => side_name(side, input.words),
    };
    input
        .words
        .format(&Msg::prompt_candidate_named(label, player))
}

/// The choices that a purpose lists as buttons of words in a way of its own: sectors, a base power
/// or toughness, letters, the names a name sticker can make, and stickers on desktop. The phone,
/// `compact`, lists stickers with the other choosers that show no card.
fn word_choices(
    prompt: &PromptView,
    selection: &ModeSelection,
    labels: &[String],
    panel: Panel,
    compact: bool,
) -> Option<Element> {
    if prompt.is(Purpose::Sector) || prompt.is(Purpose::ExchangeBaseStat) {
        Some(button_choices(selection, labels, panel))
    } else if prompt.is(Purpose::ChooseSticker) && !compact {
        Some(word_rows(
            prompt.purpose,
            selection,
            labels,
            panel,
            STICKERS_IN_ROW,
        ))
    } else if prompt.is(Purpose::ChooseLetter) {
        let in_row = ((panel.area.width / size::LETTER_PITCH) as usize).clamp(1, LETTERS_IN_ROW);
        Some(word_rows(prompt.purpose, selection, labels, panel, in_row))
    } else if prompt.is(Purpose::NamePosition) {
        let in_row = if compact { 1 } else { NAMES_IN_ROW };
        Some(word_rows(prompt.purpose, selection, labels, panel, in_row))
    } else {
        None
    }
}

/// The most stickers in a row on desktop, so that three sheets fit above the hand.
const STICKERS_IN_ROW: usize = 4;
/// The most letters in a row: all 26 in three rows, where the panel is wide enough.
const LETTERS_IN_ROW: usize = 9;
/// The names in a row on desktop. A phone gives each a row, so that a long name stays readable.
const NAMES_IN_ROW: usize = 2;

/// How many stickers with rules text are in a row on desktop, where one of four buttons is too
/// narrow to read a sentence on.
const TEXTS_IN_ROW: usize = 2;

/// The most characters a sticker's label has on one of four buttons. A longer one is rules text.
const SHORT_LABEL: usize = 24;

/// Each option has a button of words, at most `in_row` in rows that share the panel's width: the
/// names, pictures and costs of up to three sticker sheets, and the letters, are too many for one
/// column. Stickers with a sentence of rules text follow the others on wider buttons. Composed:
/// Arena has no stickers.
fn word_rows(
    purpose: Purpose,
    selection: &ModeSelection,
    labels: &[String],
    panel: Panel,
    in_row: usize,
) -> Element {
    let is_text =
        |label: &str| purpose == Purpose::ChooseSticker && label.chars().count() > SHORT_LABEL;
    let (long, short): (Vec<_>, Vec<_>) =
        (selection.options.iter().zip(labels)).partition(|(_, label)| is_text(label));
    let widest = if purpose == Purpose::NamePosition {
        size::NAME_ENTRY_WIDTH
    } else {
        size::BUTTON_WIDTH
    };
    let rows = (short.chunks(in_row).map(|row| (row, in_row, widest))).chain(
        long.chunks(TEXTS_IN_ROW)
            .map(|row| (row, TEXTS_IN_ROW, f32::INFINITY)),
    );
    let rows = rows.map(|(options, columns, widest)| {
        let columns = columns as f32;
        let share = (panel.area.width - (columns - 1.0) * size::ENTRY_GAP) / columns;
        let width = widest.min(share);
        let entries = options.iter().map(|(option, label)| {
            let mut entry = catalog::entry(purpose, label, false)
                .min_width(0.0)
                .width(width)
                .min_height(panel.button_height)
                .fit(true)
                .shrink(0.0);
            if purpose == Purpose::ChooseLetter {
                // The padding of a word would leave a narrow button no room, and shrink some letters.
                entry.style.padding = [0.0; 4];
            }
            match option.candidate {
                Some(index) => entry.on_press(Message::Button(ButtonId::Option { index })),
                None => entry.enabled(false),
            }
        });
        row()
            .gap(size::ENTRY_GAP)
            .justify_content(Justify::Center)
            .children(entries)
    });
    let mut lines = list("modes", rows)
        .gap(size::ENTRY_GAP)
        .align_items(Align::Center)
        .min_height(0.0)
        .shrink(1.0);
    lines.layer_depth = LayerDepth::AboveCards;
    lines
}

/// Each sector has a button like the colors in a short catalog (`LegP5lqmrmY` 26:03.0,
/// `lWgUE2pJg7o` 14:14.0). The choices stay in a single column even on desktop. A base power and a
/// base toughness are listed the same way, since the words are too long for a round tile on a phone.
fn button_choices(selection: &ModeSelection, labels: &[String], panel: Panel) -> Element {
    let entries = selection.options.iter().zip(labels).map(|(option, label)| {
        let entry = catalog::entry(Purpose::Sector, label, false)
            .width(size::BUTTON_WIDTH.min(panel.area.width))
            .min_height(panel.button_height)
            .fit(true)
            .shrink(0.0);
        match option.candidate {
            Some(index) => entry.on_press(Message::Button(ButtonId::Option { index })),
            None => entry.enabled(false),
        }
    });
    let mut lines = list("modes", entries)
        .gap(size::ENTRY_GAP)
        .align_items(Align::Center)
        .min_height(0.0)
        .shrink(1.0);
    lines.layer_depth = LayerDepth::AboveCards;
    lines
}

/// The choices as buttons of words, with `actions` below them. A phone held sideways has no
/// height for a note, the choices and Cancel, so there the actions stand beside the choices.
fn listed_choices(
    panel: Panel,
    choices: &[(Choice<'_>, Option<Message>)],
    slots: &PromptSlots<'_>,
    actions: Vec<Element>,
) -> Element {
    let beside = panel.landscape && panel.note_height > 0.0;
    let mut room = panel;
    if beside {
        room.area.width -= size::BUTTON_WIDTH + panel.gap;
    }
    let buttons = choices.iter().map(|(choice, action)| {
        let mut line = slots.sized(button(choice.label).enabled(choice.enabled));
        if let Some(action) = action {
            line = line.on_press(*action);
        }
        // Gold alone marks a pick here: every other choice of the list can be pressed.
        if let Some(color) = choice.ring.filter(|&ring| ring == color::GOLD) {
            line = ringed(line, color);
        }
        line
    });
    let buttons = told_apart(buttons.collect());
    let lines = room.text_choices(
        (buttons.into_iter().zip(choices))
            .map(|(line, (choice, _))| (line, choice.label, choice.enabled)),
    );
    if !beside {
        return with_actions(panel, lines, actions);
    }
    row()
        .gap(panel.gap)
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .child(lines)
        .children(actions)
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

/// Whether a choice for `purpose` outlines the options that can be taken: Arena lights only legal
/// modes (krskVfn2v5Q 16:53.0).
fn lights_legal(purpose: Purpose) -> bool {
    purpose.answers_are_modes()
        || matches!(
            purpose,
            Purpose::Modes
                | Purpose::Dungeon
                | Purpose::Room
                | Purpose::Anchor
                | Purpose::ReadAhead
                | Purpose::Form
                | Purpose::CreateTokenKind
                | Purpose::CardToCopy
                | Purpose::Door
                | Purpose::OneOf
                | Purpose::GuessManaValue
                | Purpose::Vote
                | Purpose::IgnoreDie
                | Purpose::AdjustDie
                | Purpose::DieDirection
                | Purpose::RerollStoredDice
                | Purpose::RerollDice
                | Purpose::ExchangeDie
        )
}

/// Counter kinds use the scrollable chooser. Show the count still on the permanent or player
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
    let count = if let Some(slot) = prompt.about.first() {
        let source = view.objects.iter().find(|object| object.slot == *slot)?;
        source.counters.iter().find(|c| c.kind == kind)?.count
    } else {
        let counted = (prompt.marks.iter()).find_map(|marked| match marked.on {
            Subject::Player { player } => Some(player),
            _ => None,
        })?;
        let counters = &view.players.at(counted).named_counters;
        counters.iter().find(|c| c.name == kind.name())?.count
    };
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

/// Each mode's additional cost as its badge reads: "+ {1}{U}" above a spree mode's face
/// (`iRr-GeSF0lI 24:13.0`), and "+ {0}" above a free tier's (`9NBkUDWlVXc 32:15.7`).
fn mode_costs(selection: &ModeSelection) -> Vec<Option<String>> {
    (selection.options.iter())
        .map(|option| match option.pawprints {
            Some(pawprints) => Some(PAWPRINT.repeat(usize::from(pawprints))),
            None => Some(format!("+ {}", option.additional_cost.as_deref()?)),
        })
        .collect()
}

/// A pawprint as card text writes it.
const PAWPRINT: &str = "{P}";
/// How many bytes of text [`PAWPRINT`] takes.
const PAWPRINT_BYTES: u8 = 3;

/// `action` as the chooser of `selection` shows it. The button of a budget of pawprints is an
/// ordinary one until a pawprint is spent, and can be pressed all the same (sPb-ekv9d1c
/// 1:12:42.0 and 1:12:43.0), so the confirm key presses it either way.
fn budget_action<'a>(action: &'a PromptButton, selection: &ModeSelection) -> Cow<'a, PromptButton> {
    if action.id == ButtonId::Confirm && selection.budget.is_some() {
        Cow::Owned(PromptButton {
            primary: selection.pawprints_left() != selection.budget,
            ..action.clone()
        })
    } else {
        Cow::Borrowed(action)
    }
}

/// The Done or Cancel button `action` under the chooser of `selection`.
fn chooser_action(
    action: &PromptButton,
    selection: &ModeSelection,
    input: &HudIn<'_>,
    slots: Option<&PromptSlots<'_>>,
) -> Element {
    let action = &budget_action(action, selection);
    let shown = slots.map_or_else(
        || super::super::heading::action_button(action, input.words, false),
        |slots| slots.button(action),
    );
    if action.id == ButtonId::Confirm {
        spent_pawprints(shown, selection)
    } else {
        shown
    }
}

/// For each mode of a chooser with a budget, the press that takes back one pick of it. No
/// recording shows a pick taken back, and the pile is the only place to undo a single one.
fn take_back(selection: &ModeSelection) -> Option<Vec<Option<Message>>> {
    selection.budget?;
    let presses = selection.options.iter().map(|option| {
        let index = option.candidate?;
        Some(Message::Button(ButtonId::Unpick { index }))
    });
    Some(presses.collect())
}

/// Shows the budget of `selection` on `button` in place of its word: a pawprint for each it
/// holds, those spent bright, from the left. A chooser with no budget keeps its word.
fn spent_pawprints(mut button: Element, selection: &ModeSelection) -> Element {
    let Some((budget, left)) = selection.budget.zip(selection.pawprints_left()) else {
        return button;
    };
    let bytes = |pawprints: u8| u32::from(pawprints) * u32::from(PAWPRINT_BYTES);
    button.text = Some(PAWPRINT.repeat(usize::from(budget)));
    button.spans = vec![Span {
        range: bytes(budget - left)..bytes(budget),
        style: button.style.text,
        color: Some(color::PAWPRINT_UNSPENT),
    }];
    button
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
    let lines = captions(choices.iter().map(|(choice, _)| choice));
    let width = panel.face_width(choices.len(), false, grid, lines);
    let wide = |words: &str, pad: f32| {
        slots.metrics.text_width(words, slots.text_points) + 2.0 * pad > width
    };
    choices.iter().any(|(choice, _)| {
        choice.badge.is_some_and(|badge| wide(badge, space::S))
            || choice.name.is_some_and(|name| wide(name, 0.0))
    })
}

/// The foot of the button that shows the battlefield, where `prompt`'s chooser has one.
fn toggle_bottom(prompt: &PromptView, input: &HudIn<'_>) -> Option<f32> {
    Some(
        has_browser(prompt)
            .then(|| place(prompt, input))
            .flatten()?
            .bottom(),
    )
}

fn panel(prompt: &PromptView, slots: Option<&PromptSlots<'_>>, input: &HudIn<'_>) -> Panel {
    let window = input.window.size;
    let landscape = window.width > window.height;
    let Some(slots) = slots else {
        let tray = input.profile.tray();
        let (mut area, scale) = tray.on_window(window);
        area.height += size::BUTTON_HEIGHT;
        if let Some(steps) = crate::hud::steps::bounds(Side::YOU, input.profile) {
            area.height = area.height.min((steps.y - space::S - area.y).max(0.0));
        }
        area = crate::prompts::clear_of_badges(
            crate::prompts::clear_of_log(area, input.log_panel),
            input,
        );
        return Panel {
            area,
            landscape,
            gap: tray.gap * scale,
            title_size: type_style::TITLE.size,
            subtitle_size: if landscape {
                type_style::MENU.size
            } else {
                type_style::BODY.size
            },
            font_scale: input.font_scale,
            button_height: size::BUTTON_HEIGHT,
            note_size: type_style::BODY.size,
            note_height: 0.0,
        };
    };
    let gap = slots.metrics.gap;
    let area = slots.clearance;
    // The phone's Phase button sits at the top edge of the play area. At enlarged font scales,
    // use the full vertical room below the opponent's strip/orb and keep the panel left of Phase.
    // The button that shows the battlefield reaches further down than those, so the title
    // starts under it.
    let phase = input.profile.slot(SlotName::PhaseIcon);
    let enlarged = input.font_scale > 1.0 && !landscape;
    let opponent_bottom = input
        .profile
        .slot(SlotName::PlayerOpponent)
        .map_or(area.y, |opponent| {
            let strip = opponent.rect.bottom();
            let orb = crate::hud::players::face_centre(Side::OPPONENT, input.profile).y
                + kit_ui::widgets::card_chooser::line_height(
                    input.profile.data().play.life.text.style(),
                ) / 2.0;
            strip.max(orb)
        });
    let top = if enlarged {
        area.y
            .max(opponent_bottom)
            .max(toggle_bottom(prompt, input).unwrap_or(0.0))
    } else {
        phase.map_or(area.y, |phase| area.y.max(phase.rect.bottom()))
    } + gap;
    let bottom = slots
        .scene
        .and_then(PlacementScene::viewer_controls_bounds)
        .map_or(area.bottom(), |orb| orb.y.min(area.bottom()))
        - gap;
    let (start, end) = if landscape {
        slots.middle_room()
    } else {
        (area.x, area.right())
    };
    let left = start.max(area.x + gap);
    let mut right = end.min(area.right() - gap);
    if enlarged && let Some(phase) = phase {
        right = right.min(phase.rect.x - gap);
    }
    let width = if landscape {
        right - left
    } else {
        (right - left).min(size::DOCK_MAX_WIDTH)
    };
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
        subtitle_size: slots.subtitle_size(),
        font_scale: input.font_scale,
        button_height: slots.dock.height,
        // A long sentence leaves the choices more room at the least size a phone allows.
        note_size: slots.text_points,
        note_height: 0.0,
    }
}
