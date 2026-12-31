//! Flat card choices, including the captions, selected copies and chooser controls.

use std::collections::BTreeMap;

use glam::Vec2;
use kit_base::geometry::Rect;
use kit_base::tokens::{badge, color, ratio, shadow, size, space, type_style};
use kit_base::typography::TypeStyle;
use kit_frame::frame::Role;

mod pile;

pub use pile::Picks;

use super::list;
use crate::element::{
    Align, Anchor, Direction, Element, Filter, Justify, LayerDepth, Position, Shadow, Shown,
    TextAlign, Timing, column, row, text,
};

/// A face the player can choose, described without its action.
#[derive(Clone, Copy)]
pub struct Choice<'a> {
    pub label: &'a str,
    pub face: Option<Shown>,
    pub enabled: bool,
    pub badge: Option<&'a str>,
    /// The badge is only icons, such as a mode's pawprints: it has no panel behind it and stays
    /// bright over a choice that is dimmed (sPb-ekv9d1c 1:12:44.0).
    pub bare_badge: bool,
    /// The choice's own name, above its badge: a tier's, as "Fira" over "+ {2}".
    pub name: Option<&'a str>,
    /// The rim and halo around a face, absent when it has no highlight.
    pub ring: Option<[u8; 4]>,
    /// The part of the face that the choice stands for, outlined over it, as shares of the
    /// face's width and height from its top left corner: a dungeon's room, when every room of
    /// the dungeon shows the same card.
    pub mark: Option<Rect>,
    /// A number badge on the face's left edge, under its name: the evidence a card collects.
    pub corner: Option<&'a str>,
}

/// How much room a choice and its captions have, in logical points.
#[derive(Clone, Copy)]
pub struct Tile {
    pub width: f32,
    pub share: f32,
    pub aspect: f32,
    pub scale: f32,
    /// The interface font-scale multiplier (`1.0` at 100%), which makes caption lines taller
    /// than their type style says.
    pub text: f32,
    /// Height reserved for captions above each face, in unscaled points.
    pub upper: f32,
    /// What the captions above each face are multiplied by, `1.0` at their full size.
    pub shrink: f32,
    /// The smallest type size, in points, that a caption shrinks to before it is cut with an
    /// ellipsis. `0.0` lets it shrink without limit.
    pub least: f32,
    pub hover: (f32, Timing),
}

#[must_use]
pub fn line_height(style: TypeStyle) -> f32 {
    style.size * style.line_height
}

/// The column of two-line captions above a face: each is an optional heading over a detail
/// line, shrunk to fit `share` down to `least` points.
fn captions_above<'a>(
    captions: Option<impl Iterator<Item = (&'a str, String)>>,
    tile: Tile,
    enabled: bool,
) -> Element {
    let Tile {
        share,
        scale: stage,
        text: text_scale,
        upper,
        shrink,
        least,
        ..
    } = tile;
    let scale = stage * shrink;
    column()
        .min_height(upper * stage)
        .justify_content(Justify::End)
        .align_items(Align::Center)
        .children(captions.into_iter().flatten().map(|(heading, detail)| {
            let line = |words: &str, style| {
                let mut label = caption_text(words, style, share, scale, enabled)
                    .min_height(line_height(style) * scale * text_scale);
                label.style.fit = true;
                label.style.fit_least = least;
                label
            };
            column()
                .align_items(Align::Center)
                .children((!heading.is_empty()).then(|| line(heading, type_style::WAY_HEADING)))
                .child(line(&detail, type_style::WAY_CAPTION))
                .child(Element::new(Role::Region).height(space::S * scale))
        }))
}

/// A card button with optional two-line captions. Without captions, the option's label
/// goes below the face. An empty list leaves the face to speak for itself.
#[must_use]
pub fn card_button<'a>(
    choice: Choice<'_>,
    tile: Tile,
    captions: Option<impl Iterator<Item = (&'a str, String)>>,
) -> Element {
    let Choice {
        label,
        face,
        enabled,
        badge,
        bare_badge,
        name,
        ring,
        mark,
        corner,
    } = choice;
    let Tile {
        width,
        share,
        aspect,
        scale,
        upper,
        least,
        hover,
        ..
    } = tile;
    let height = width * aspect;
    let face = face.map(|face| {
        face_element(face, tile, ring, enabled, mark)
            .children(corner.map(|label| corner_badge(label, width, least)))
    });
    let caption_below = captions.is_none().then(|| {
        column()
            .align_items(Align::Center)
            .gap(space::M * scale)
            .child(Element::new(Role::Region).height(height * (hover.0 - 1.0)))
            // The row reserves two lines for the label, so a longer one is cut with an ellipsis
            // instead of growing the button over the prompt's heading.
            .child(
                caption_text(
                    label,
                    type_style::WAY_CAPTION,
                    share.max(width),
                    scale,
                    enabled,
                )
                .line_clamp(2),
            )
    });
    let caption_above = (upper > 0.0).then(|| captions_above(captions, tile, enabled));
    // A badge keeps to one line, shrinking to fit over its face, so that every face in a row
    // starts at the same height whatever its badge says, such as a dungeon room's name.
    let badge = badge.map(|label| {
        let lit = enabled || bare_badge;
        let mut badge = caption_text(label, type_style::WAY_CAPTION, share, scale, lit);
        if bare_badge {
            badge.style.padding = [space::S, 0.0, space::S, 0.0];
        } else {
            badge = badge
                .padding(space::S)
                .background(color::PANEL)
                .radius(type_style::WAY_CAPTION.size);
        }
        badge.style.fit = true;
        badge
    });
    let name = name.map(|name| {
        let mut name = caption_text(name, type_style::WAY_CAPTION, share, scale, enabled);
        name.style.fit = true;
        name
    });
    let mut button = Element::new(Role::Button);
    button.style.direction = Direction::Column;
    button
        .name(label)
        .background([0; 4])
        .border(([0; 4], 0.0))
        .align_items(Align::Center)
        .children(caption_above)
        .children(name)
        .children(badge)
        .children(face)
        .children(caption_below)
        .enabled(enabled)
}

/// A badge that says `label` over the left edge of a card face `width` points wide, just under
/// its name bar, in type of at least `least` points. It lets presses through to the face.
#[must_use]
pub fn corner_badge(label: &str, width: f32, least: f32) -> Element {
    // The numerals of a badge on a table card are this share of the card's width too.
    let style = TypeStyle {
        size: (ratio::CORNER_BADGE_TEXT * width).max(least),
        ..type_style::WAY_CAPTION
    };
    let padding = style.size * ratio::CORNER_BADGE_PADDING;
    Element::new(Role::Region)
        .name("number badge")
        .padding(padding)
        // A single digit is narrower than its line is tall: keep its badge a circle.
        .min_width(line_height(style) + 2.0 * padding)
        .justify_content(Justify::Center)
        .radius(style.size)
        .background(badge::COUNTER)
        .border((color::METAL_BRIGHT, size::MENU_BORDER))
        .position(Position::Absolute)
        .inset([
            Some(ratio::CORNER_BADGE_TOP * width),
            None,
            None,
            Some(ratio::CORNER_BADGE_LEFT * width),
        ])
        .passes(true)
        .child(text(label).style(style).color(color::TYPE).passes(true))
}

/// The gold ring a selected face wears, drawn around `mark`'s part of a face `width` by
/// `height` points instead of around the whole face. It lets presses through to the face.
fn marked_part(mark: Rect, width: f32, height: f32) -> Element {
    let ring = size::ORDER_ITEM_RING;
    Element::new(Role::Region)
        .name("marked part")
        .position(Position::Absolute)
        .inset([
            Some(mark.y * height - ring),
            None,
            None,
            Some(mark.x * width - ring),
        ])
        .width(mark.width * width + 2.0 * ring)
        .height(mark.height * height + 2.0 * ring)
        .border((color::GOLD, ring))
        .radius(ring)
        .passes(true)
}

/// The card face of a button: sized by the tile, ringed when highlighted, marked when the choice
/// has a mark, grayed out when disabled, and enlarged on hover when the tile asks for it.
fn face_element(
    face: Shown,
    tile: Tile,
    ring: Option<[u8; 4]>,
    enabled: bool,
    mark: Option<Rect>,
) -> Element {
    let Tile {
        width,
        aspect,
        hover,
        ..
    } = tile;
    let height = width * aspect;
    let mut element = Element {
        shows: Some(face),
        ..Element::new(Role::Region)
    }
    .name("face")
    .width(width)
    .height(height)
    .radius(width * ratio::WAY_FACE_RADIUS)
    .parent_highlight_shadow(&shadow::WAY_HIGHLIGHT);
    if let Some(color) = ring {
        element = ringed(element, color);
    }
    if let Some(mark) = mark {
        element = element.child(marked_part(mark, width, height));
    }
    if !enabled {
        // The face stays opaque so the choice behind it cannot show through.
        return element.filter(vec![
            Filter::Grayscale(ratio::WAY_DISABLED_GRAYSCALE),
            Filter::Brightness(ratio::WAY_DISABLED_BRIGHTNESS),
        ]);
    }
    if hover.0 > 1.0 {
        element.style.scale_on_hover = Some(hover);
        element.style.scale_origin = Vec2::new(0.5, 0.0);
    }
    element
}

fn caption_text(words: &str, style: TypeStyle, share: f32, scale: f32, enabled: bool) -> Element {
    let shadows = shadow::WAY_CAPTION
        .into_iter()
        .map(|shadow| Shadow {
            y: shadow.y * scale,
            blur: shadow.blur * scale,
            ..shadow
        })
        .collect();
    text(words)
        .style(TypeStyle {
            size: style.size * scale,
            ..style
        })
        .text_align(TextAlign::Center)
        .drop_shadow(shadows)
        .max_width(share)
        .color(if enabled {
            color::TEXT
        } else {
            color::WAY_DISABLED_INK
        })
}

/// How many caption lines stand over each face of a row, so that every face starts at the same
/// height: a name and a badge, a badge alone, or none.
#[must_use]
pub fn captions<'a>(choices: impl Iterator<Item = &'a Choice<'a>>) -> u8 {
    choices
        .map(|choice| u8::from(choice.name.is_some()) + u8::from(choice.badge.is_some()))
        .max()
        .unwrap_or(0)
}

/// The space, text sizes and action height for a panel of choices.
#[derive(Clone, Copy)]
pub struct Panel {
    pub area: Rect,
    pub gap: f32,
    pub title_size: f32,
    pub subtitle_size: f32,
    pub font_scale: f32,
    pub button_height: f32,
    pub landscape: bool,
    /// The type size of the heading's note, a sentence of the card.
    pub note_size: f32,
    /// The height the heading's note takes under the subtitle, or zero without a note.
    pub note_height: f32,
}

impl Panel {
    /// Leaves room in the heading for `note`, which [`Self::view`] writes under the subtitle.
    /// The words wrap over the panel's width.
    #[must_use]
    pub fn noting(self, note: Option<&str>) -> Self {
        let style = type_style::BODY;
        let size = self.note_size * self.font_scale;
        let room = (self.area.width - 2.0 * self.gap).max(size);
        #[expect(clippy::cast_precision_loss, reason = "a sentence of a card")]
        let lines = note.map_or(0.0, |note| {
            (note.chars().count() as f32 * size * ratio::TEXT_ADVANCE / room).ceil()
        });
        Self {
            note_height: lines * size * style.line_height,
            ..self
        }
    }

    /// Puts the heading and choices together in the panel's space. `note` is what every choice
    /// has in common, under the subtitle.
    #[must_use]
    pub fn view(
        self,
        title: &str,
        subtitle: &str,
        note: Option<&str>,
        choices: Element,
    ) -> Element {
        let label = |words, style| {
            text(words)
                .style(style)
                .text_align(TextAlign::Center)
                .passes(true)
        };
        let mut heading = column()
            .align_items(Align::Stretch)
            .shrink(0.0)
            .padding(self.gap)
            .background(color::PANEL)
            .radius(self.title_size)
            .passes(true)
            .child(label(
                title,
                TypeStyle {
                    size: self.title_size,
                    ..type_style::TITLE
                },
            ))
            .children((!subtitle.is_empty()).then(|| {
                label(
                    subtitle,
                    TypeStyle {
                        size: self.subtitle_size,
                        ..type_style::BODY
                    },
                )
            }))
            .children(note.map(|note| {
                label(
                    note,
                    TypeStyle {
                        size: self.note_size,
                        ..type_style::BODY
                    },
                )
            }));
        heading.layer_depth = LayerDepth::AboveCards;
        let area = self.area;
        // On a narrow phone at an enlarged font scale, centering an overflowing column pushes
        // the heading up over the toggle button or top strip above `area.y`.
        let justify = if !self.landscape && self.font_scale > 1.0 {
            Justify::Start
        } else {
            Justify::Center
        };
        let mut panel = column()
            .name("prompt")
            .width(area.width)
            .height(area.height)
            .gap(self.gap)
            .align_items(Align::Stretch)
            .justify_content(justify)
            .child(heading)
            .child(choices);
        panel.anchor = Some(Anchor::Point(
            Vec2::new(area.x + area.width / 2.0, area.y),
            Vec2::new(0.5, 0.0),
        ));
        panel
    }

    /// A scrollable list of options whose text can wrap within each supplied control.
    #[must_use]
    pub fn text_choices<'a>(
        self,
        choices: impl Iterator<Item = (Element, &'a str, bool)>,
    ) -> Element {
        let gap = self.gap;
        // Choices that complete the note's sentence are a few words each, so they stand side by
        // side on an upright phone too, where the note leaves no height for a column of them.
        let across = self.landscape || self.note_height > 0.0;
        let width = if across {
            let columns = size::MODE_LANDSCAPE_COLUMNS;
            (self.area.width - (columns - 1.0) * gap) / columns
        } else {
            self.area.width
        };
        let buttons = choices.map(|(mut button, words, enabled)| {
            let mut label = text(words)
                .style(button.style.text)
                .text_align(TextAlign::Center)
                .passes(true);
            label.style.color = if enabled {
                button.style.color
            } else {
                Some(color::DISABLED_INK)
            };
            button.text = None;
            button.style.fit = false;
            button.style.direction = Direction::Column;
            button.style.height = None;
            button.style.padding[0] = gap / 2.0;
            button.style.padding[2] = gap / 2.0;
            button
                .width(width)
                .shrink(0.0)
                .min_height(self.button_height)
                .align_items(Align::Stretch)
                .justify_content(Justify::Center)
                .child(label)
        });
        let mut choices = list("modes", buttons)
            .gap(gap)
            .align_items(Align::Stretch)
            .justify_content(if across {
                Justify::Center
            } else {
                Justify::Start
            })
            .min_height(0.0)
            .shrink(1.0);
        choices.layer_depth = LayerDepth::AboveCards;
        if across {
            choices.style.direction = Direction::Row;
            choices.style.wrap = true;
        }
        choices
    }

    /// How wide [`Self::face_choices`] draws each of `count` faces, `picked` where the
    /// player picks several and `captions` the lines over each ([`captions`]).
    #[must_use]
    pub fn face_width(&self, count: usize, picked: bool, geometry: Grid, captions: u8) -> f32 {
        let columns = count.clamp(1, 4);
        let rows = count.div_ceil(columns).max(1);
        let gap = self.gap;
        let pick_scale = if picked {
            ratio::CHOOSER_PICK_SCALE
        } else {
            0.0
        };
        let heading = self.heading_height(picked);
        let footer_gaps = if picked { 2.0 } else { 1.0 };
        let height_per_row = (self.area.height
            - heading
            - self.button_height
            - gap * (rows as f32 + footer_gaps + 2.0)
            - self.caption_height(captions) * rows as f32)
            / (rows as f32 + pick_scale);
        ((self.area.width - gap * (columns as f32 - 1.0)) / columns as f32)
            .min(height_per_row / geometry.aspect)
            .min(geometry.max_width)
            .max(geometry.min_width.max(1.0))
    }

    /// How tall the title and subtitle stand over the faces, `picked` where the player picks
    /// several.
    fn heading_height(&self, picked: bool) -> f32 {
        let subtitle_lines = if self.landscape || !picked {
            1.0
        } else if self.font_scale > 1.0 {
            3.0 // scene-literals: 3.0 reserves three wrapped subtitle lines at enlarged font scale.
        } else {
            2.0
        };
        (self.title_size * type_style::TITLE.line_height
            + subtitle_lines * self.subtitle_size * type_style::BODY.line_height)
            * self.font_scale
            + self.note_height
            + 2.0 * self.gap
    }

    /// How tall a row's captions stand over its faces: `lines` of them, the last a padded
    /// badge, or none.
    fn caption_height(&self, lines: u8) -> f32 {
        if lines == 0 {
            0.0
        } else {
            f32::from(lines) * line_height(type_style::WAY_CAPTION) * self.font_scale
                + 2.0 * space::S
        }
    }

    /// Rows of card buttons, a thumbnail for each earlier pick, and the action buttons.
    #[must_use]
    pub fn face_choices<T: Clone + PartialEq + std::fmt::Debug + 'static>(
        self,
        choices: &[(Choice<'_>, Option<T>)],
        picked: Option<Picks<'_, T>>,
        geometry: Grid,
        actions: impl IntoIterator<Item = Element>,
    ) -> Element {
        let columns = choices.len().clamp(1, 4);
        let rows = choices.len().div_ceil(columns).max(1);
        let gap = self.gap;
        let captions = captions(choices.iter().map(|(choice, _)| choice));
        let badge_height = self.caption_height(captions);
        // A pile beside the actions hangs below their line, over the shaded table, so the
        // choices keep the size they have in a chooser of one pick.
        let taken = picked.filter(|picks| picks.take_back.is_some());
        let beside = taken.and_then(|picks| {
            let width = self.face_width(choices.len(), false, geometry, captions);
            self.pile_card_beside(picks.most, width, geometry.min_width)
        });
        let pile_beside = beside.is_some();
        let under = picked.is_some() && !pile_beside;
        let heading = self.heading_height(under);
        let width = self.face_width(choices.len(), under, geometry, captions);
        let height = width * geometry.aspect;
        let tile = Tile {
            width,
            share: width,
            aspect: geometry.aspect,
            scale: 1.0,
            text: 1.0,
            upper: 0.0,
            shrink: 1.0,
            least: 0.0,
            hover: (
                geometry.hover.0.min(1.0 + gap / width.max(1.0)),
                geometry.hover.1,
            ),
        };
        // Leave three quarters of a card between two modes on a wide table
        // (krskVfn2v5Q 16:53.0). The phone and crowded rows keep the usual gap.
        let column_gap = if choices.len() == 2 && geometry.hover.0 > 1.0 && picked.is_none() {
            (self.area.width - 2.0 * width)
                .min(width * ratio::TWO_MODE_GAP)
                .max(gap)
        } else {
            gap
        };
        let wide = beside.unwrap_or_else(|| {
            let wide = width * ratio::CHOOSER_PICK_SCALE;
            // A card of a pile is pressed, so it is never narrower than a press needs.
            taken.map_or(wide, |_| wide.max(geometry.min_width))
        });
        let tall = wide * geometry.aspect;
        let stacked = heading
            + rows as f32 * (height + badge_height + gap)
            + if under { tall + gap } else { 0.0 }
            + gap
            + self.button_height;
        let mut options = column().name("modes").gap(gap).align_items(Align::Center);
        let buttons = (choices.iter())
            .map(|(choice, action)| grid_button(*choice, action.as_ref(), tile, badge_height));
        let mut buttons = told_apart(buttons.collect()).into_iter();
        for _ in 0..rows {
            let line = buttons.by_ref().take(columns);
            options = options.child(row().gap(column_gap).children(line));
        }
        // The width the thumbnails take side by side, for where they stand beside the choices.
        let thumbnails = picked.map_or(0, |picks| {
            picks.counts.iter().map(|&n| usize::from(n)).sum()
        });
        #[expect(clippy::cast_precision_loss, reason = "at most four columns")]
        let across = columns as f32 * (width + column_gap) - column_gap;
        let step = taken.map(|_| {
            let room = if pile_beside {
                self.room_beside_actions()
            } else if self.sideways(stacked) {
                self.area.width - across - gap
            } else {
                self.area.width
            };
            pile::step(thumbnails, wide, room, geometry.min_width)
        });
        let mut picks = picked.map(
            |Picks {
                 counts, take_back, ..
             }| {
                if let Some((take_back, step)) = take_back.zip(step) {
                    return pile::pile(choices, counts, take_back, (wide, tall), step);
                }
                self.thumbnails(choices, counts, (wide, tall))
            },
        );
        #[expect(clippy::cast_precision_loss, reason = "a few thumbnails")]
        let row_width = (thumbnails > 0).then_some(thumbnails as f32 * (wide + gap) - gap);
        let mut body = if pile_beside {
            self.pile_beside_actions(options, picks, actions)
        } else if let Some(pile) = picks.take_if(|_| taken.is_some() && self.sideways(stacked)) {
            self.pile_under_actions(options, pile, actions)
        } else {
            self.arrange(options, picks, actions, (stacked, row_width))
        };
        body.layer_depth = LayerDepth::AboveCards;
        body
    }
}

impl Panel {
    /// The choices, the thumbnails of earlier picks and the actions, as a column `stacked`
    /// points high. On a short landscape window, such as a phone held sideways, the actions
    /// under the choices can push the panel's content past its space, and the heading then
    /// spills over the opponent's life total above it. There the actions and the thumbnails
    /// stand beside the choices, as the window has width to spare.
    fn arrange(
        self,
        options: Element,
        picks: Option<Element>,
        actions: impl IntoIterator<Item = Element>,
        (stacked, beside): (f32, Option<f32>),
    ) -> Element {
        let gap = self.gap;
        let actions = row().gap(gap).children(actions);
        let body = column().gap(gap).align_items(Align::Center);
        if self.sideways(stacked) {
            // The thumbnails of earlier picks stand in the same row, only as wide as they are,
            // and are left out while there are none: a row of them under the choices would
            // push the heading up over the opponent's life total.
            let picks = picks.zip(beside).map(|(picks, wide)| picks.width(wide));
            body.child(
                row()
                    .gap(gap)
                    .align_items(Align::Center)
                    .child(options)
                    .children(picks)
                    .child(actions),
            )
        } else {
            body.child(options).children(picks).child(actions)
        }
    }
}

/// A shared aspect ratio, width range and pointer hover for cards in a chooser.
#[derive(Clone, Copy)]
pub struct Grid {
    pub aspect: f32,
    pub min_width: f32,
    pub max_width: f32,
    pub hover: (f32, Timing),
}

/// `element` with the ring of a highlighted choice.
#[must_use]
pub fn ringed(element: Element, color: [u8; 4]) -> Element {
    element
        .border((color, size::ORDER_ITEM_RING))
        .box_shadow(vec![Shadow::new(0.0, 0.0, space::M, color)])
}

/// Gives the buttons that share a name a place after it, such as "Urza's Saga: {2}, {T} (2 of 2)".
/// Two permanents with the same name offer the same way, and two dice can show the same number.
/// Such buttons show the same label and face, so only the element's name (what locators and the
/// duplicate check read) changes.
#[must_use]
pub fn told_apart(mut buttons: Vec<Element>) -> Vec<Element> {
    let names: Vec<String> = buttons.iter().map(|button| button.name.clone()).collect();
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    for (button, name) in buttons.iter_mut().zip(&names) {
        let total = names.iter().filter(|other| *other == name).count();
        let place = seen.entry(name).or_insert(0);
        *place += 1;
        if total > 1 {
            button.name = format!("{name} ({place} of {total})");
        }
    }
    buttons
}

fn grid_button<T: Clone + PartialEq + std::fmt::Debug + 'static>(
    choice: Choice<'_>,
    action: Option<&T>,
    tile: Tile,
    badge_height: f32,
) -> Element {
    let mut button = card_button(choice, tile, Some(std::iter::empty()))
        .width(tile.width)
        .height(tile.width * tile.aspect + badge_height)
        .shrink(0.0)
        .justify_content(if badge_height > 0.0 {
            Justify::End
        } else {
            Justify::Center
        });
    if choice.face.is_none() {
        // A choice with no card, such as a die, is a panel with the corners of a card, and wears the
        // ring that a card's face would.
        button = button
            .background(color::PANEL)
            .radius(tile.width * ratio::WAY_FACE_RADIUS)
            .child(caption_text(
                choice.label,
                type_style::WAY_CAPTION,
                tile.width,
                tile.scale,
                choice.enabled,
            ));
        if let Some(color) = choice.ring {
            button = ringed(button, color);
        }
    }
    if let Some(action) = action {
        button = button.on_press(action.clone());
    }
    button
}
