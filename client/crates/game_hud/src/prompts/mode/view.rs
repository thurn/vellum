//! The card chooser shows one face per way, with unavailable ways dimmed.

use std::borrow::Cow;

use glam::Vec2;
use kit_base::data::profiles::SlotName;
use kit_base::geometry::Rect;
use kit_base::pose::Curve;
use vellum_messages::{Arg, ArgName, MessageId, Msg};
use vellum_protocol::prompt::{
    ButtonId, Click, ModeOption, ModeSelection, PromptButton, PromptView, Purpose, ShapeBody,
    WayCaption, WayDisplay,
};
use vellum_protocol::protocol::{Candidate, CandidateView, CastingName, ObjectView, Side, Status};

use super::{Mode, piles};
use crate::hud::HudIn;
use crate::hud::placement_scene::{Group, PlacementScene, rect};
use crate::hud::players::face_centre;
use crate::prompts::{
    bar, clear_of_badges, clear_of_log, feature::Details, modal_selection, shade, ways,
};
use game_art::badges::evidence_text;
use game_table::faces::FaceList;
use game_table::words::Words;
use kit_base::tokens::{ratio, size, space, type_style};
use kit_ui::element::{
    Align, Anchor, Element, Justify, LayerDepth, Shown as Showing, TextAlign, Timing, column, row,
    text,
};
use kit_ui::input::{FaceId, FaceSize};
use kit_ui::widgets::card_chooser::{Choice, Tile, card_button, line_height, told_apart};

pub(super) fn view(prompt: &PromptView, input: &HudIn, mut bar: Element) -> Element {
    if let ShapeBody::Mode { piles, .. } = &prompt.body
        && !piles.is_empty()
    {
        return piles::view(prompt, piles, input, bar);
    }
    if let Some(buttons) = super::unlock::buttons(prompt, input) {
        bar.children.push(buttons);
    } else if modal_selection(prompt).is_some() {
        bar.children.insert(0, shade(input));
    } else if let Some((row, tray)) = ways_row(prompt, input) {
        bar.children.insert(0, shade(input));
        bar.children.push(row);
        if ways_with_centered_controls(prompt, input) {
            let (heading, cancel) = centered_controls(prompt, input, tray);
            bar.children.push(heading);
            bar.children.extend(cancel);
        }
    }
    bar
}

/// The desktop ways chooser places its own title and Cancel. An offered cast keeps its
/// separate decline in the action dock, and compact layouts keep their prompt bar.
pub(in crate::prompts) fn ways_with_centered_controls(
    prompt: &PromptView,
    input: &HudIn<'_>,
) -> bool {
    input.profile.data().table.banded.is_none()
        && (prompt.is(Purpose::Act) || prompt.is(Purpose::Madness))
        && modal_selection(prompt).is_none()
        && ways(prompt).next().is_some()
}

fn centered_controls(
    prompt: &PromptView,
    input: &HudIn<'_>,
    tray: Rect,
) -> (Element, Option<Element>) {
    let window = input.window;
    let center = tray.x + tray.width / 2.0;
    let top_fraction = 0.055; // scene-literals: 0.055 is the heading's top at 9-iWvWANENU 38:06.0.
    let (top, title_style, body_style) =
        bar::fit_heading_above_opponent(prompt, input, |_| window.size.height * top_fraction);
    let asks = bar::title(prompt, input.words, input.view.is_some_and(bar::acting_for));
    let fit = |line: Element| line.width(tray.width).fit(true);
    let mut heading = column()
        .align_items(Align::Center)
        .passes(true)
        .children((!asks.is_empty()).then(|| {
            fit(text(&asks)
                .style(title_style)
                .text_align(TextAlign::Center)
                .passes(true))
        }))
        .children(bar::subtitle(prompt, input.words, body_style.size).map(fit));
    heading.anchor = Some(Anchor::Point(Vec2::new(center, top), Vec2::new(0.5, 0.0)));
    heading.layer_depth = LayerDepth::AboveCards;
    let cancel = prompt
        .buttons
        .iter()
        .find(|b| b.id == ButtonId::Decline || (prompt.is(Purpose::Madness) && b.primary))
        .map(|b| {
            let mut button = bar::action_button(b, input.words, false).width(size::BUTTON_WIDTH);
            let center_fraction = 0.81; // scene-literals: 0.81 is Cancel's center at 9-iWvWANENU 38:06.0.
            let y = window.size.height * center_fraction;
            // The phase stops stay full size on short windows and still take presses here.
            let y = crate::hud::steps::bounds(Side::YOU, input.profile).map_or(y, |steps| {
                y.max(steps.bottom() + space::S + size::BUTTON_HEIGHT / 2.0)
            });
            button.anchor = Some(Anchor::Point(Vec2::new(center, y), Vec2::splat(0.5)));
            button.layer_depth = LayerDepth::AboveCards;
            button
        });
    (heading, cancel)
}

/// The face each option of `selection` shows: a modal spell's face with that mode's text, or
/// a venture's dungeon card ([`venture_card`]), or the card of the token it creates.
pub(in crate::prompts) fn modal_faces(
    prompt: &PromptView,
    selection: &ModeSelection,
    input: &HudIn<'_>,
) -> Vec<Option<FaceId>> {
    let source = prompt
        .about
        .first()
        .zip(input.view)
        .and_then(|(slot, view)| view.objects.iter().find(|object| object.slot == *slot));
    selection
        .options
        .iter()
        .map(|option| {
            if prompt.is(Purpose::Sector) {
                return None;
            }
            let faces = input.faces?;
            if let Some(token) = option.token_printing.as_deref() {
                return faces.find(token);
            }
            if option.face_down {
                return faces.face_down_option();
            }
            match venture_card(prompt, option, input) {
                Some((dungeon, _)) => faces.find(dungeon),
                None => faces.mode_face(input.view?, prompt, source?, option, input.words),
            }
        })
        .collect()
}

/// The dungeon card a venture's chooser shows for `option`, and for a room the room's name to
/// write over it, since every room of a dungeon shows the same card. "Choose a dungeon" names
/// each dungeon by its candidate's label. "Choose a room" numbers each room by its place in
/// the dungeon the deciding player's venture marker is in, which their view names with its
/// rooms (CR 309.5a: "they move their venture marker from the room it is on to the next room,
/// following the direction of an arrow pointing away from the room their venture marker is
/// on.").
pub(in crate::prompts) fn venture_card<'a>(
    prompt: &PromptView,
    option: &ModeOption,
    input: &HudIn<'a>,
) -> Option<(&'a str, Option<&'a str>)> {
    let view = input.view?;
    let Status::Deciding { decision } = &view.status else {
        return None;
    };
    let candidate = decision.candidates.get(usize::from(option.candidate?))?;
    match prompt.purpose {
        Purpose::Dungeon => Some((candidate.label.as_literal()?, None)),
        Purpose::Room => {
            let Candidate::Number { n } = candidate.option else {
                return None;
            };
            let side = decision.acting_for.unwrap_or(Side::YOU);
            let dungeon = view.players.at(side).dungeon.as_ref()?;
            let room = dungeon.rooms.get(usize::try_from(n).ok()?)?;
            Some((&dungeon.name, Some(room)))
        }
        _ => None,
    }
}

/// Where the ways to use a card stand and how large their faces are, measured before they are drawn.
struct WaysTray<'a> {
    tray: Rect,
    displays: Cow<'a, [WayDisplay]>,
    /// Points to a unit of the tray's space.
    per_stage: f32,
    banded: bool,
    centered_pair: bool,
    /// The heights of the words over and under each face.
    upper: f32,
    lower: f32,
    /// How much the type over the faces shrinks so that a long caption leaves the face room.
    shrink: f32,
    gap: f32,
    /// How much a face grows under the pointer.
    hover: f32,
    /// A face's width, and the width each way has for itself.
    width: f32,
    share: f32,
}

/// The box that the ways to use a card and their words take, which the prompt's question keeps
/// clear of. None for a prompt that offers no ways.
pub(in crate::prompts) fn ways_area(prompt: &PromptView, input: &HudIn) -> Option<Rect> {
    let ways: Vec<&PromptButton> = ways(prompt).collect();
    if ways.is_empty() {
        return None;
    }
    let measured = measure_ways(prompt, &ways, input);
    let card = input.profile.tray().card;
    let height = (measured.upper + measured.lower) * measured.per_stage
        + measured.width * card.height / card.width;
    Some(Rect {
        height: height.min(measured.tray.height),
        ..measured.tray
    })
}

/// How each of `ways` is captioned: as `prompt` says, and with its label where only that names it.
fn captioned<'a>(prompt: &'a PromptView, ways: &[&PromptButton]) -> Cow<'a, [WayDisplay]> {
    let mut displays = Cow::Borrowed(displays(prompt));
    for way in ways {
        if !displays.iter().any(|display| display.button == way.id)
            && let Some(caption) = cast_caption(&way.label)
        {
            displays.to_mut().push(WayDisplay {
                button: way.id,
                captions: vec![caption],
                level: None,
                evidence: None,
                label_below: false,
            });
        }
    }
    // A label below the card can overlap the prompt bar on a small phone. If another
    // option already needs space above its card, put plain labels in that space too.
    if displays.iter().any(|display| !display.captions.is_empty()) {
        for way in ways {
            let captions = || {
                vec![WayCaption {
                    heading: Msg::default(),
                    name: way.label.clone(),
                    casting: None,
                }]
            };
            match displays.iter().position(|display| display.button == way.id) {
                None => displays.to_mut().push(WayDisplay {
                    button: way.id,
                    captions: captions(),
                    level: None,
                    evidence: None,
                    label_below: false,
                }),
                Some(at) if displays[at].label_below => {
                    let display = &mut displays.to_mut()[at];
                    display.captions = captions();
                    display.label_below = false;
                }
                Some(_) => {}
            }
        }
    }
    displays
}

/// The portrait tray leaves a column for Phase. Center a pair of abilities across the
/// table below it and above the viewer's life total (jD7VqaT8VC8 at 35:22.5).
fn ability_pair(
    prompt: &PromptView,
    ways: &[&PromptButton],
    input: &HudIn,
    tray: Rect,
    gap: f32,
) -> Option<Rect> {
    if ways.len() != 2
        || !prompt.is(Purpose::Act)
        || input.window.size.width > input.window.size.height
        || !displays(prompt).is_empty()
        || !ways.iter().any(|way| {
            matches!(
                way.label,
                Msg::Id(
                    MessageId::PromptCandidateTapFor | MessageId::PromptCandidateActivateCost,
                    _
                )
            )
        })
    {
        return None;
    }
    let bands = input.profile.bands()?;
    let phase = input.profile.slot(SlotName::PhaseIcon)?.rect;
    let scene = input.placement_scene?;
    let top = tray.y.max(phase.bottom() + gap);
    // Keep the centered pair above a prompt pill that wrapped above the viewer's controls
    // (for example in wider locales such as Japanese on a compact portrait phone).
    let controls = scene.viewer_controls_bounds()?.y;
    let ceiling = scene
        .prompt_pill()
        .filter(|pill| pill.y < controls)
        .map_or(controls, |pill| pill.y);
    let bottom = ceiling - gap;
    (bottom > top).then(|| rect(bands.left, top, bands.right - bands.left, bottom - top))
}

/// Measures `ways`, the ways to use a card that `prompt` offers, for the tray they are drawn in.
fn measure_ways<'a>(prompt: &'a PromptView, ways: &[&PromptButton], input: &HudIn) -> WaysTray<'a> {
    let space = input.profile.tray();
    let (tray, per_stage) = space.on_window(input.window.size);
    let gap = space.gap * per_stage;
    let pair = ability_pair(prompt, ways, input, tray, gap);
    let mut tray = clear_of_badges(clear_of_log(pair.unwrap_or(tray), input.log_panel), input);
    #[expect(clippy::cast_precision_loss, reason = "a card has a few ways")]
    let count = ways.len() as f32;
    // Keep the dimmed stack visible beside the choices on a compact window.
    if let Some(left) = input
        .placement_scene
        .and_then(|scene| scene.stack_left_in(tray))
    {
        let width = left - tray.x - gap;
        if width >= (space.least * count + space.gap * (count + 1.0)) * per_stage {
            tray.width = width;
        }
    }
    let tray_wide = tray.width / per_stage;
    let displays = captioned(prompt, ways);
    let mut upper = displays
        .iter()
        .map(|way| {
            caption_lines(way)
                .map(|(caption, starts_group)| {
                    let heading = if !starts_group || caption.heading.is_empty() {
                        0.0
                    } else {
                        line_height(type_style::WAY_HEADING)
                    };
                    (heading + line_height(type_style::WAY_CAPTION)) * input.font_scale + space::S
                })
                .sum::<f32>()
        })
        .fold(0.0, f32::max);
    let lower = if ways
        .iter()
        .any(|way| !(displays.iter()).any(|shown| shown.button == way.id && !shown.label_below))
    {
        space::M + 2.0 * line_height(type_style::WAY_CAPTION) * input.font_scale
    } else {
        0.0
    };
    let banded = input.profile.data().table.banded.is_some();
    let mut shrink = 1.0;
    if banded
        && upper > 0.0
        && let Some(opponent) = input.profile.slot(SlotName::PlayerOpponent)
    {
        let strip_bottom = opponent.rect.bottom();
        let life = input.profile.data().play.life.text.style();
        let life_bottom = face_centre(Side::OPPONENT, input.profile).y + line_height(life) / 2.0;
        let clear = strip_bottom.max(life_bottom) + space::S * per_stage;
        let shift = (clear - tray.y).max(0.0);
        tray.y += shift;
        // A cost that names each card it takes writes more lines than a short window holds
        // over a face. Shrink them until the narrowest face fits above the viewer's life total.
        // The table lifts the viewer's orb above the hand, so ask where it stands.
        let own_orb_top = input
            .placement_scene
            .and_then(PlacementScene::viewer_orb)
            .map_or(tray.bottom(), |(_, orb)| orb.y);
        let room = (own_orb_top - space::S * per_stage - tray.y) / per_stage
            - lower
            - space.least * space.card.height / space.card.width;
        if upper > room {
            let smallest = input.profile.data().checks.text_points.unwrap_or(0.0)
                / (type_style::WAY_CAPTION.size * per_stage);
            shrink = (room / upper).max(smallest).min(1.0);
            upper *= shrink;
        }
        let target_height =
            input.profile.data().checks.target_points * space.card.height / space.card.width;
        tray.height = (tray.height - shift).max((upper + lower) * per_stage + target_height);
    }
    let hover = if !banded && !displays.is_empty() {
        ratio::WAY_HOVER_SCALE
    } else {
        1.0
    };
    let face_tall = (tray.height - (upper + lower) * per_stage) / hover;
    let share = ((tray.width - gap * (count - 1.0)) / count).max(0.0);
    let width = (((tray_wide - space.gap) / count - space.gap).clamp(space.least, space.most)
        * per_stage)
        .min(face_tall * space.card.width / space.card.height)
        .min(share)
        .max(0.0);
    if pair.is_some() {
        let height = width * space.card.height / space.card.width + (upper + lower) * per_stage;
        tray.y += (tray.height - height).max(0.0) / 2.0;
        tray.height = height.min(tray.height);
    }
    WaysTray {
        tray,
        displays,
        per_stage,
        banded,
        centered_pair: pair.is_some(),
        upper,
        lower,
        shrink,
        gap,
        hover,
        width,
        share,
    }
}

fn ways_row(prompt: &PromptView, input: &HudIn) -> Option<(Element, Rect)> {
    let ways: Vec<&PromptButton> = ways(prompt).collect();
    if ways.is_empty() {
        return None;
    }
    let space = input.profile.tray();
    let WaysTray {
        tray,
        displays,
        per_stage,
        banded,
        centered_pair,
        upper,
        lower: _,
        shrink,
        gap,
        hover,
        width,
        share,
    } = measure_ways(prompt, &ways, input);
    let spread = ways.len() == 2 && ways_with_centered_controls(prompt, input);
    let (gap, share) = if spread {
        let center_span = 0.22; // scene-literals: 0.22 separates the face centers at 9-iWvWANENU 38:06.0.
        let gap = (input.window.size.width * center_span - width)
            .clamp(gap, (tray.width - 2.0 * width).max(gap));
        (gap, width)
    } else {
        (gap, share)
    };
    let hover = hover.min(1.0 + gap / width.max(1.0));
    let hover_timing = Timing::new(input.data.flat.way_hover_ms, 0.0, Curve::EASE);
    let tile = Tile {
        width,
        share,
        aspect: space.card.height / space.card.width,
        scale: per_stage,
        text: input.font_scale,
        upper,
        shrink,
        least: input.profile.data().checks.text_points.unwrap_or(0.0),
        hover: (hover, hover_timing),
    };
    let drawn = ways
        .into_iter()
        .zip(way_faces(prompt, input))
        .map(|(way, face)| {
            let printed = face
                .and_then(|face| input.faces?.get(face)?.text.mana_cost.as_deref())
                .unwrap_or_default();
            let face = shown_face(face, input.faces);
            let mut button = draw_way(way, (face, printed), &displays, tile, input.words);
            if spread || centered_pair {
                // A longer cost must not push the other face away from the center.
                button = button.width(share);
            } else if banded {
                // Keep the press target at least the profile's touch width even when a short
                // landscape window scales a card narrower than `target_points`.
                let touch = input.profile.data().checks.target_points.min(share);
                button = button.min_width(touch);
            }
            button
        })
        .collect::<Vec<_>>();
    let drawn = told_apart(drawn);
    let choices = row().gap(gap).align_items(Align::Start).children(drawn);
    let vertical = if banded { Align::Start } else { Align::Center };
    let mut element = row()
        .name(super::WAYS)
        .width(tray.width)
        .height(tray.height)
        .justify_content(Justify::Center)
        .align_items(vertical)
        .child(choices);
    let mut top = tray.y;
    // Moving a full-width pair back above the viewer's rows can cover Phase and View Battlefield.
    if !centered_pair
        && let (Some(scene), Some(slot)) = (
            input.placement_scene,
            input.profile.slot(SlotName::PromptWays),
        )
    {
        let area = slot.rect;
        let above = area.bottom() - tray.height;
        let candidates = [top, above]
            .into_iter()
            .filter(|&top| top >= area.y && (upper == 0.0 || top >= tray.y))
            .map(|top| rect(tray.x, top, tray.width, tray.height).into());
        let avoids = vec![Group::YourRows.children(), Group::Stack.children()];
        if let Some((_, placed)) = scene.place("ways to use a card", avoids, candidates) {
            top = placed.y;
        }
    }
    element.anchor = Some(Anchor::Point(Vec2::new(tray.x, top), Vec2::ZERO));
    Some((element, Rect { y: top, ..tray }))
}

/// Some additional costs have no dedicated display. Write their wording over the face, which
/// already names the spell. A heading with the name would shrink to fit and could be drawn
/// smaller than the options under it.
fn cast_caption(label: &Msg) -> Option<WayCaption> {
    let Msg::Id(MessageId::PromptCandidateCastWith, args) = label else {
        return None;
    };
    let (_, Arg::Msg(options)) = args.iter().find(|(key, _)| *key == ArgName::Options)? else {
        return None;
    };
    Some(WayCaption {
        heading: Msg::default(),
        name: options.as_ref().clone(),
        casting: None,
    })
}

/// A face already names its source. Show its cost or its tap and mana output
/// (hLEgbzXzmhM at 9:15), keeping the full button name for navigation.
fn ability_caption(label: &Msg, words: &Words) -> Option<String> {
    let Msg::Id(id, args) = label else {
        return None;
    };
    args.iter().find_map(|(key, value)| match (id, key, value) {
        (MessageId::PromptCandidateActivateCost, ArgName::Cost, Arg::Msg(cost)) => {
            Some(words.format(cost))
        }
        (MessageId::PromptCandidateTapFor, ArgName::Mana, Arg::Text(mana)) => {
            Some(words.format(&Msg::prompt_way_tap_mana(mana.as_str())))
        }
        _ => None,
    })
}

/// Consecutive costs with the same heading share it, even when their mana costs differ.
fn caption_lines(display: &WayDisplay) -> impl Iterator<Item = (&WayCaption, bool)> {
    display.captions.iter().enumerate().map(|(index, caption)| {
        let starts_group = index == 0 || display.captions[index - 1].heading != caption.heading;
        (caption, starts_group)
    })
}

/// The button of `way`, with its face and the mana cost that the face prints.
fn draw_way(
    way: &PromptButton,
    (face, printed): (Option<Showing>, &str),
    displays: &[WayDisplay],
    tile: Tile,
    words: &Words,
) -> Element {
    let display = displays.iter().find(|display| display.button == way.id);
    let evidence = display
        .and_then(|display| display.evidence)
        .map(evidence_text);
    let captions = display
        .filter(|display| !display.label_below)
        .map(|display| {
            caption_lines(display).map(|(caption, starts_group)| {
                let name = words.format(&caption.name);
                let name = name.trim();
                let detail = caption
                    .casting
                    .as_ref()
                    // The face of a face-down card prints its cost, and Arena's caption over it is
                    // the keyword alone (`VBLoMG5n7uQ 23:23.5`).
                    .filter(|cost| !cost.mana.is_empty() && !cost.kind.is_face_down())
                    // So is the caption over a face that prints the cost of its keyword
                    // (`pKgGyMU878o 26:36.6`), except warp's (`EyXrltZ1IBE 4:56.0`).
                    .filter(|cost| {
                        cost.kind == CastingName::Warp
                            || !cost.kind.replaces_printed_cost()
                            || cost.mana != printed
                    })
                    .map_or_else(|| name.to_owned(), |cost| format!("{name} {}", cost.mana));
                let heading = if starts_group {
                    words.format(&caption.heading)
                } else {
                    String::new()
                };
                (heading, detail)
            })
        })
        .map(Iterator::collect::<Vec<_>>);
    let label = words.format(&way.label);
    let cost = face.and_then(|_| ability_caption(&way.label, words));
    card_button(
        Choice {
            label: cost.as_deref().unwrap_or(&label),
            face,
            enabled: way.enabled,
            badge: None,
            bare_badge: false,
            name: None,
            ring: None,
            mark: None,
            corner: evidence.as_deref(),
        },
        tile,
        (captions.as_ref()).map(|captions| {
            (captions.iter()).map(|(heading, detail)| (heading.as_str(), detail.clone()))
        }),
    )
    .name(&label)
    .on_press(Mode::message(Click::Button { button: way.id }))
}

fn displays(prompt: &PromptView) -> &[WayDisplay] {
    match &prompt.body {
        ShapeBody::Mode { displays, .. } => displays,
        _ => &[],
    }
}

fn shown_face(face: Option<FaceId>, faces: Option<&FaceList>) -> Option<Showing> {
    let face = face?;
    let listed = faces?.get(face)?;
    Some(if listed.plate.is_some() {
        Showing::CutoutFace(face, FaceSize::Full)
    } else {
        Showing::Face(face, FaceSize::Full)
    })
}

/// The face for each way of using the card, in button order, where it is known.
pub(in crate::prompts) fn way_faces<'a>(
    prompt: &'a PromptView,
    input: &'a HudIn,
) -> impl Iterator<Item = Option<FaceId>> + 'a {
    let about = match &prompt.body {
        ShapeBody::Mode { about, .. } => about.first(),
        _ => None,
    };
    let object = input
        .view
        .zip(about)
        .and_then(|(view, slot)| view.objects.iter().find(|object| object.slot == *slot));
    let candidates = match input.view.map(|view| &view.status) {
        Some(Status::Deciding { decision }) => &decision.candidates[..],
        _ => &[],
    };
    let payment = displays(prompt)
        .iter()
        .flat_map(|way| &way.captions)
        .any(|caption| caption.casting.is_none() && !caption.heading.is_empty());
    ways(prompt).map(move |way| {
        let (faces, object) = (input.faces?, object?);
        if payment {
            return object
                .printing
                .and_then(|ix| faces.printing(ix))
                .or_else(|| faces.find(object.name.as_deref()?));
        }
        let face_down = (displays(prompt).iter())
            .filter(|display| display.button == way.id)
            .flat_map(|display| &display.captions)
            .find_map(|caption| faces.face_down_way(caption.casting.as_ref()?.kind));
        face_down.or_else(|| way_face(faces, object, way.id, candidates))
    })
}

/// A cast or land uses a card face. An activated ability uses its stack plate.
fn way_face(
    faces: &FaceList,
    object: &ObjectView,
    id: ButtonId,
    candidates: &[CandidateView],
) -> Option<FaceId> {
    let name = object.name.as_deref()?;
    let printed = || object.printing.and_then(|ix| faces.printing(ix));
    let nth = match id {
        ButtonId::Ability { nth } => nth,
        ButtonId::Face { face: 0 } => return printed().or_else(|| faces.face_of(name, 0)),
        ButtonId::Face { face } => return faces.face_of(name, face),
        ButtonId::Option { index } => {
            let candidate = candidates.get(usize::from(index))?;
            match candidate.option {
                // Show the front for an exiled card or a permanent its controller can turn up.
                Candidate::Yes | Candidate::TurnFaceUp { .. } => {
                    return printed().or_else(|| faces.face_of(name, 0));
                }
                Candidate::Cast { .. } => return faces.cast_choice_face(object, candidate),
                // The back face of a card whose faces are both lands.
                Candidate::PlayLand {
                    face: Some(face), ..
                } => return faces.face_of(name, face),
                // Each mana ability of a land that taps for more than one kind of mana is a
                // way, and each way shows the land, so that the way is a card-sized target.
                Candidate::PlayLand { .. } | Candidate::Mana { .. } => {
                    return printed()
                        .or_else(|| faces.land_face(name))
                        .or_else(|| faces.find(name));
                }
                // A Room with another ability to activate shows the half that the way unlocks.
                Candidate::Unlock { door, .. } => {
                    return faces.find(&object.doors.as_ref()?.door(door).name);
                }
                Candidate::Activate { .. } | Candidate::PlotTop { .. } => {
                    if let Some(face) = candidate
                        .text
                        .as_deref()
                        .and_then(|rules| faces.activation_choice_face(object, rules))
                    {
                        return Some(face);
                    }
                    candidate.nth.unwrap_or(0)
                }
                _ => candidate.nth.unwrap_or(0),
            }
        }
        _ => return None,
    };
    faces.choice_plate(name, object.printing, nth)
}

pub(super) fn details(input: &HudIn<'_>) -> Details {
    Details::Ways {
        faces: input
            .prompt
            .into_iter()
            .flat_map(|prompt| way_faces(prompt, input))
            .collect(),
        acting_for: input.view.is_some_and(bar::acting_for),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(name: &str) -> Element {
        Element::new(kit_frame::frame::Role::Button).name(name)
    }

    #[test]
    fn two_sources_offering_the_same_way_get_places_in_their_names() {
        let buttons = told_apart(vec![
            named("Urza's Saga: {2}, {T}"),
            named("Urza's Saga: {2}, {T}"),
            named("Cancel"),
        ]);
        let names: Vec<&str> = buttons.iter().map(|b| b.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Urza's Saga: {2}, {T} (1 of 2)",
                "Urza's Saga: {2}, {T} (2 of 2)",
                "Cancel"
            ]
        );
    }
}
