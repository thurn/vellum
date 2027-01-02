//! The prompt shape `Catalog`: one entry of a list, such as a card name, color, or creature type.
//!
//! The table is shaded and the entries stand in the catalog slot. Searchable catalogs (card names
//! and creature types) sit inside a framed panel with a `"Filter..."` search field above a
//! bounded scrolling list, matching Arena's card-name chooser (`xc8o0M3H124 8:47.0`). Short
//! catalogs (colors, Magical Hack's words) stay a plain scrolling column.

use glam::Vec2;
use vellum_messages::Msg;
use vellum_protocol::prompt::{Click, PromptView, Purpose, ShapeBody};

use super::{Catalog, FIELD, Message, State, is_searchable, matching};
use crate::hud::HudIn;
use crate::prompts::{Piles, shade};
use game_table::table::tray_bottom;
use kit_base::tokens::{color, size, space, type_style};
use kit_base::{data::profiles::SlotName, geometry::Rect};
use kit_frame::frame::Role;
use kit_ui::element::{Align, Anchor, Element, Justify, LayerDepth, column, row, text};
use kit_ui::widgets::{field, list};

/// What the flat layer shows for `prompt`: the shade over the table, then the prompt bar, then
/// the catalog over the shade.
pub(super) fn view(state: &State, prompt: &PromptView, input: &HudIn, bar: Element) -> Element {
    let mut bar = bar;
    if let ShapeBody::Catalog {
        entries,
        about,
        chosen,
        mana,
    } = &prompt.body
    {
        if let Some(mana) = mana {
            bar.children.push(super::wheel::view(
                mana,
                super::inline_decline(prompt),
                input,
            ));
            return bar;
        }
        let entries: Vec<String> = entries
            .iter()
            .map(|entry| input.words.format(entry))
            .collect();
        let catalog = if is_searchable(prompt) {
            let space = searchable_space(prompt, input, &bar);
            searchable_panel(state, &entries, *chosen, input, space)
        } else if !about.is_empty() {
            types_row(&entries, prompt.purpose, *chosen, input)
        } else {
            entries_column(&entries, prompt.purpose, *chosen, input, &bar)
        };
        bar.children.insert(0, shade(input));
        bar.children.push(catalog);
    }
    bar
}

/// The catalog uses the profile's `prompt.catalog` slot on phones and the tray space on
/// desktop. A supplied bottom edge replaces the phone slot's default limit at the middle band.
fn catalog_space(input: &HudIn, bottom: Option<f32>) -> Rect {
    let mut space = input.profile.slot(SlotName::PromptCatalog).map_or_else(
        || input.profile.tray().on_window(input.window.size).0,
        |slot| slot.rect,
    );
    if let Some(bottom) = bottom {
        space.height = (bottom - space::S - space.y).max(0.0);
    } else if let Some(stacked) = input.profile.slot(SlotName::PromptStacked) {
        let limit = stacked.rect.y - space::S;
        space.height = space.height.min((limit - space.y).max(0.0));
    }
    // The phase button under the menu stands at the right end of the space the catalog's top
    // lies in, so the panel keeps left of it, as the prompt tray does.
    if let Some(phase) = input.profile.slot(SlotName::PhaseIcon) {
        let button = phase.rect;
        let overlaps_rows = button.y < space.bottom() && space.y < button.bottom();
        let limit = button.x - space::S;
        if overlaps_rows && button.x > space.x && space.right() > limit {
            space.width = limit - space.x;
        }
    }
    crate::prompts::clear_of_badges(crate::prompts::clear_of_log(space, input.log_panel), input)
}

/// The instruction and action buttons may rise when the hand needs more room. The floating
/// bar gives its catalog action groups explicit heights so the list can stop above them.
fn bar_top(bar: &Element) -> Option<f32> {
    tops(bar).min_by(f32::total_cmp)
}

/// The top of each part of the bar that says where it lies.
fn tops(bar: &Element) -> impl Iterator<Item = f32> {
    bar.children.iter().filter_map(|child| {
        let Some(Anchor::Point(point, origin)) = child.anchor else {
            return None;
        };
        let height = child.style.height.or(child.style.min_height)?;
        Some(point.y - origin.y * height)
    })
}

/// Where the search panel lies. Under a hand looked at before the choice, which the prompt holds
/// up in a row, it starts below the cards and keeps the catalog's usual foot. A phone held upright
/// has little room left there, so its list reaches down to the prompt's words, across the
/// viewer's life total as the short list of `entries_column` does.
fn searchable_space(prompt: &PromptView, input: &HudIn, bar: &Element) -> Rect {
    let mut space = catalog_space(input, None);
    let cards = Piles::of(prompt)
        .and_then(|piles| tray_bottom(&piles.held(None), input.profile.tray(), input.window.size));
    if let Some(cards) = cards {
        let top = (cards + space::S).max(space.y);
        let foot = if portrait(input) {
            tops(bar)
                .filter(|&words| words > space.bottom())
                .min_by(f32::total_cmp)
                .map_or(space.bottom(), |words| words - space::S)
        } else {
            space.bottom()
        };
        space.height = (foot - top).max(0.0);
        space.y = top;
        // On a landscape phone, the tray card above the heading leaves too little height for
        // the filter field and an entry. Put the search panel below the heading instead, down
        // to the viewer's strip, so it covers neither the card nor the heading.
        if !portrait(input)
            && input.profile.slot(SlotName::PromptCatalog).is_some()
            && space.height < size::CATALOG_TIGHT_HEIGHT
        {
            let window = input.profile.window();
            let safe_bottom = window.size.height - window.safe_area.bottom - space::S;
            let heading_bottom = bar
                .children
                .iter()
                .filter_map(|child| {
                    let Some(Anchor::Point(point, origin)) = child.anchor else {
                        return None;
                    };
                    let height = child.style.height.or(child.style.min_height)?;
                    let top = point.y - origin.y * height;
                    let bottom = top + height;
                    (top < safe_bottom && bottom > space.bottom() - space::S).then_some(bottom)
                })
                .max_by(f32::total_cmp)
                .unwrap_or(space.bottom());
            let below_top = heading_bottom + space::S;
            if safe_bottom - below_top > space.height {
                space.y = below_top;
                space.height = safe_bottom - below_top;
                if let Some(banded) = input.profile.data().table.banded {
                    let right_limit =
                        window.size.width - window.safe_area.right - banded.dock_room - space::S;
                    if right_limit > space.x {
                        space.width = space.width.min(right_limit - space.x);
                    }
                }
            }
        }
    }
    if prompt.is(Purpose::NonbasicLandType) || prompt.is(Purpose::LandType) {
        leave_stack_visible(&mut space, input);
    }
    space
}

/// Keep the resolving spell or ability readable beside its choices, as Arena does with
/// the five colors (`UrGalw_f35w` 20:52.0).
fn leave_stack_visible(space: &mut Rect, input: &HudIn) {
    if let Some(left) = input
        .placement_scene
        .and_then(|scene| scene.stack_left_in(*space))
    {
        let beside = left - space::S - space.x;
        if beside >= size::ENTRY_HEIGHT {
            space.width = space.width.min(beside);
        }
    }
}

/// Framed search panel for card names and creature types: a `"Filter..."` text field above a
/// scrolling list of matching entries, bounded inside `catalog_space` so it never runs off screen
/// and keeping a steady top edge as the list filters (matching Arena `xc8o0M3H124 8:47.0`).
fn searchable_panel(
    state: &State,
    entries: &[String],
    chosen: Option<u16>,
    input: &HudIn,
    space: Rect,
) -> Element {
    let tight = space.height < size::CATALOG_TIGHT_HEIGHT;
    let target = input.profile.data().checks.target_points;
    let entry_height = if tight {
        target.max(size::CATALOG_TIGHT_ENTRY_HEIGHT)
    } else {
        size::ENTRY_HEIGHT
    };
    let panel_padding = if tight { 2.0 } else { size::MENU_PADDING };
    let panel_gap = if tight { 2.0 } else { space::M };
    let row_gap = if tight { space::S } else { size::ENTRY_GAP };

    let mut field_state = input.fields.get(FIELD);
    FIELD.clone_into(&mut field_state.placeholder);
    let query = field_state.text.clone();

    let matched = matching(&query, entries, input.words);
    let highlight = if matched.is_empty() {
        0
    } else {
        state.highlight.min(matched.len() - 1)
    };

    let rows: Vec<Element> = if matched.is_empty() {
        vec![
            text(&input.words.format(&Msg::hud_remaining_no_matching_names()))
                .style(type_style::BODY)
                .color(color::TEXT_DIM),
        ]
    } else {
        matched
            .iter()
            .enumerate()
            .map(|(row, &entry_index)| {
                let index = u16::try_from(entry_index).unwrap_or(u16::MAX);
                let is_chosen = chosen == Some(index);
                let is_highlighted = row == highlight;
                searchable_entry(
                    &entries[entry_index],
                    index,
                    row,
                    entry_height,
                    is_chosen,
                    is_highlighted,
                )
                .shrink(0.0)
            })
            .collect()
    };

    let field_height = (type_style::FIELD.size * type_style::FIELD.line_height
        + 2.0 * size::FIELD_PADDING_Y
        + 2.0 * size::FIELD_BORDER)
        .max(target);
    let chrome = 2.0 * panel_padding + 2.0 * size::MENU_BORDER + field_height + panel_gap;
    // Enlarged prompt words can leave less than one entry's height above them. The panel then
    // starts higher, so that one entry can always be pressed.
    let mut space = space;
    let short = (chrome + entry_height - space.height).max(0.0);
    space.y -= short;
    space.height += short;
    let list_max = (space.height - chrome).max(0.0);
    let panel_width = (space.width - 2.0 * space::M)
        .min(size::CATALOG_SEARCH_MAX_WIDTH)
        .max(size::ENTRY_MIN_WIDTH.min(space.width));

    let mut search = field(FIELD, &field_state).min_height(target).shrink(0.0);
    if tight {
        search.style.padding = [
            size::CATALOG_TIGHT_FIELD_PADDING_Y,
            size::FIELD_PADDING_X,
            size::CATALOG_TIGHT_FIELD_PADDING_Y,
            size::FIELD_PADDING_X,
        ];
    }
    let entries_list = list("entries", rows)
        .gap(row_gap)
        .align_items(Align::Stretch)
        .max_height(list_max);

    let panel = column()
        .name(super::SEARCH_PANEL)
        .width(panel_width)
        .height(space.height)
        .gap(panel_gap)
        .padding(panel_padding)
        .background(color::SURFACE)
        .border((color::METAL, size::MENU_BORDER))
        .radius(size::MENU_RADIUS)
        .align_items(Align::Stretch)
        .child(search)
        .child(entries_list);

    let mut placed = column()
        .name(super::NAME)
        .width(space.width)
        .height(space.height)
        .justify_content(Justify::Center)
        .align_items(Align::Center)
        .child(panel);
    placed.anchor = Some(Anchor::Point(Vec2::new(space.x, space.y), Vec2::ZERO));
    if portrait(input) {
        // A life orb, which normally draws after the prompt, may lie under the list.
        placed.layer_depth = LayerDepth::AboveCards;
    }
    placed
}

/// Whether the window is a phone held upright.
fn portrait(input: &HudIn) -> bool {
    input.window.size.width <= input.window.size.height
        && input.profile.data().hud.floating_prompt.is_some()
}

/// Plain scrolling column for short catalogs (colors, Magical Hack words).
fn entries_column(
    entries: &[String],
    purpose: Purpose,
    chosen: Option<u16>,
    input: &HudIn,
    bar: &Element,
) -> Element {
    let portrait = portrait(input);
    let mut space = catalog_space(input, if portrait { bar_top(bar) } else { None });
    if purpose == Purpose::Color {
        leave_stack_visible(&mut space, input);
    }
    let rows = (entries.iter().enumerate()).map(|(index, words)| {
        let index = u16::try_from(index).unwrap_or(u16::MAX);
        entry(purpose, words, chosen == Some(index))
            .min_width(size::ENTRY_MIN_WIDTH.min(space.width))
            .on_press(Catalog::message(Click::Entry { index }))
            .shrink(0.0)
    });
    let mut entries = list("entries", rows)
        .gap(size::ENTRY_GAP)
        .align_items(Align::Stretch)
        .max_height(space.height);
    if portrait {
        // The taller list can cross a life orb, which normally draws after the prompt.
        entries = entries.background(color::SURFACE).radius(size::MENU_RADIUS);
        entries.layer_depth = LayerDepth::AboveCards;
    }
    let mut placed = column()
        .name(super::NAME)
        .width(space.width)
        .height(space.height)
        .justify_content(Justify::Center)
        .align_items(Align::Center)
        .child(entries);
    placed.anchor = Some(Anchor::Point(Vec2::new(space.x, space.y), Vec2::ZERO));
    placed
}

/// Where the row of types under the cards a prompt holds up lies, and how it is divided.
struct TypesRow {
    /// The box of the whole row, both lines of it where it has two.
    area: Rect,
    /// How many tiles a line has.
    columns: usize,
    /// The width of a tile: the same for all, or `padding` and `letter` for each letter.
    tile: TileWidth,
}

#[derive(Clone, Copy)]
enum TileWidth {
    Even(f32),
    ByLetters { padding: f32, letter: f32 },
}

impl TileWidth {
    fn of(self, words: &str) -> f32 {
        match self {
            Self::Even(width) => width,
            Self::ByLetters { padding, letter } => padding + letter * words.chars().count() as f32,
        }
    }
}

impl TypesRow {
    /// The row for `entries`. A phone held upright is too narrow for one line, so its row has
    /// two. A phone held sideways has the prompt's words right under its cards, so its row lies
    /// across the strip under the viewer's life total, with tiles as wide as their words need, on
    /// two lines where one can't hold the words at a readable size.
    fn new(entries: &[String], input: &HudIn) -> Self {
        let window = input.window.size;
        let safe = input.window.safe_area;
        let (tray, _) = input.profile.tray().on_window(window);
        let gaps = |columns: usize| columns.saturating_sub(1) as f32 * space::S;
        let height = |lines: usize| lines as f32 * size::TYPE_TILE_HEIGHT + gaps(lines);
        let (x, width) = (
            safe.left + space::M,
            window.width - safe.left - safe.right - 2.0 * space::M,
        );
        let half = entries.len().div_ceil(2);
        let even = |width: f32, columns: usize| {
            TileWidth::Even(
                ((width - gaps(columns)) / columns.max(1) as f32).min(size::TYPE_TILE_MAX_WIDTH),
            )
        };
        let Some(metrics) = input.profile.data().hud.floating_prompt else {
            // The cards of the fan end above the bottom of the tray, which reaches the viewer's
            // orb.
            let height = height(1);
            return Self {
                area: Rect {
                    x,
                    y: tray.bottom() - height,
                    width,
                    height,
                },
                columns: entries.len(),
                tile: even(width, entries.len()),
            };
        };
        let dock = (input.profile.slot(SlotName::PromptDock))
            .filter(|_| window.width > window.height)
            .map(|slot| slot.rect);
        let Some(dock) = dock else {
            return Self {
                area: Rect {
                    x,
                    y: tray.bottom() + space::S,
                    width,
                    height: height(2),
                },
                columns: half,
                tile: even(width, half),
            };
        };
        let width = dock.right() - x;
        let padding = space::L;
        // The width each letter of the fullest line can have, on lines of `columns` tiles.
        let letter = |columns: usize| {
            (entries.chunks(columns.max(1)))
                .map(|line| {
                    let letters: usize = line.iter().map(|words| words.chars().count()).sum();
                    let room = width - gaps(line.len()) - padding * line.len() as f32;
                    room / letters.max(1) as f32
                })
                .fold(f32::INFINITY, f32::min)
        };
        let readable = metrics.character_width * type_style::LOG_TURN.size;
        let (columns, lines) = if letter(entries.len()) >= readable {
            (entries.len(), 1)
        } else {
            (half, 2)
        };
        let height = height(lines);
        let y = dock.y + (dock.height - size::TYPE_TILE_HEIGHT) / 2.0;
        Self {
            area: Rect {
                x,
                y: y.min(window.height - safe.bottom - height),
                width,
                height,
            },
            columns,
            tile: TileWidth::ByLetters {
                padding,
                letter: letter(columns),
            },
        }
    }
}

/// The box of the row of types `prompt` shows under the cards it holds up, which the prompt's
/// words keep clear of. None for any other prompt.
pub(in crate::prompts) fn types_area(prompt: &PromptView, input: &HudIn) -> Option<Rect> {
    let ShapeBody::Catalog { entries, about, .. } = &prompt.body else {
        return None;
    };
    if about.is_empty() || is_searchable(prompt) {
        return None;
    }
    let entries: Vec<String> = (entries.iter())
        .map(|entry| input.words.format(entry))
        .collect();
    Some(TypesRow::new(&entries, input).area)
}

/// The card types or basic land types as one row of tiles under the cards the prompt holds up
/// (`ShapeBody::Catalog::about`), laid out by [`TypesRow`].
fn types_row(entries: &[String], purpose: Purpose, chosen: Option<u16>, input: &HudIn) -> Element {
    let small = input.profile.data().hud.floating_prompt.is_some();
    let TypesRow {
        area,
        columns,
        tile,
    } = TypesRow::new(entries, input);
    let mut tiles = (entries.iter().enumerate()).map(|(index, words)| {
        let index = u16::try_from(index).unwrap_or(u16::MAX);
        let icon = icon(purpose, words);
        type_tile(
            words,
            icon,
            index,
            chosen == Some(index),
            (tile.of(words), small),
        )
    });
    let lines: Vec<Element> = std::iter::from_fn(|| {
        let line: Vec<Element> = tiles.by_ref().take(columns).collect();
        (!line.is_empty()).then(|| row().gap(space::S).children(line))
    })
    .collect();
    let mut placed = column()
        .name(super::NAME)
        .width(area.width)
        .gap(space::S)
        .align_items(Align::Center)
        .children(lines);
    placed.layer_depth = LayerDepth::AboveCards;
    placed.anchor = Some(Anchor::Point(Vec2::new(area.x, area.y), Vec2::ZERO));
    placed
}

/// One type of `types_row`: its icon over its name, ringed while it is the one `chosen`.
/// `small` is whether the prompt floats over a small window, whose tiles have smaller words.
fn type_tile(
    words: &str,
    icon: Option<String>,
    index: u16,
    chosen: bool,
    (width, small): (f32, bool),
) -> Element {
    let style = if small {
        type_style::LOG_TURN
    } else {
        type_style::BODY
    };
    let (face, rim) = entry_colors(chosen);
    let mut tile = Element::new(Role::Button).name(words);
    tile.style.padding = [space::S; 4];
    let mut name = text(words)
        .style(style)
        .width(width - 2.0 * space::S)
        .fit(true);
    name.style.text_align = kit_ui::element::TextAlign::Center;
    tile.width(width)
        .height(size::TYPE_TILE_HEIGHT)
        .justify_content(Justify::Center)
        .align_items(Align::Center)
        .child(
            column()
                .align_items(Align::Center)
                .children(icon.map(|icon| text(&icon).style(style)))
                .child(name),
        )
        .radius(size::MENU_RADIUS)
        .background(face)
        .border((rim, size::TRAY_PILE_BORDER))
        .color(color::TEXT)
        .selected(chosen)
        .on_press(Catalog::message(Click::Entry { index }))
}

/// The face and the rim of an entry of a short catalog, by whether it is the one chosen.
fn entry_colors(chosen: bool) -> ([u8; 4], [u8; 4]) {
    if chosen {
        (color::ENTRY_CHOSEN, color::HEADING)
    } else {
        (color::ENTRY, color::ENTRY_RIM)
    }
}

/// One entry in a searchable catalog: gold when `chosen`, highlighted as the active row when
/// `highlighted`, and sending `Message::Pick` with its session index and visible row.
fn searchable_entry(
    words: &str,
    index: u16,
    row: usize,
    height: f32,
    chosen: bool,
    highlighted: bool,
) -> Element {
    let mut element = Element::new(Role::Button).name(words);
    element.text = Some(words.to_owned());
    element.style.text = type_style::ENTRY;
    element.style.text_align = kit_ui::element::TextAlign::Center;
    element.style.padding = [space::S, size::ENTRY_PADDING, space::S, size::ENTRY_PADDING];
    let (face, rim) = if chosen {
        (color::ENTRY_CHOSEN, color::HEADING)
    } else if highlighted {
        (color::MENU_ACTIVE, color::HEADING)
    } else {
        (color::ENTRY, color::ENTRY_RIM)
    };
    element
        .min_height(height)
        .radius(height / 2.0)
        .background(face)
        .border((rim, size::TRAY_PILE_BORDER))
        .color(color::TEXT)
        .selected(chosen)
        .on_press(Message::Pick { entry: index, row })
}

/// The icon of the entry `words` of a short catalog, as rules text writes it: a card type's, or
/// the mana symbol of a color, colorless or a basic land type. Reads the entry itself, since a restricted
/// choice can omit any of the five colors.
fn icon(purpose: Purpose, words: &str) -> Option<String> {
    let symbol = match purpose {
        Purpose::CardType => return Some(format!("{{type:{words}}}")),
        Purpose::Color
        | Purpose::ColorOrColorless
        | Purpose::ArtifactOrColor
        | Purpose::BasicLandType => match words {
            "White" | "Plains" => "{W}",
            "Blue" | "Island" => "{U}",
            "Black" | "Swamp" => "{B}",
            "Red" | "Mountain" => "{R}",
            "Green" | "Forest" => "{G}",
            "Colorless" => "{C}",
            "Artifacts" => return Some("{type:Artifact}".to_owned()),
            _ => return None,
        },
        _ => return None,
    };
    Some(symbol.to_owned())
}

/// One entry in a short list, ringed while it is the one `chosen`.
pub(in crate::prompts) fn entry(purpose: Purpose, words: &str, chosen: bool) -> Element {
    let mut element = Element::new(Role::Button).name(words);
    // The short catalogs use the icon beside the name (UrGalw_f35w 45:18.5).
    element.text = Some(
        icon(purpose, words).map_or_else(|| words.to_owned(), |icon| format!("{icon} {words}")),
    );
    element.style.text = type_style::ENTRY;
    element.style.text_align = kit_ui::element::TextAlign::Center;
    element.style.padding = [space::S, size::ENTRY_PADDING, space::S, size::ENTRY_PADDING];
    let (face, rim) = entry_colors(chosen);
    element
        .min_width(size::ENTRY_MIN_WIDTH)
        .min_height(size::ENTRY_HEIGHT)
        .radius(size::ENTRY_HEIGHT / 2.0)
        .background(face)
        .border((rim, size::TRAY_PILE_BORDER))
        .color(color::TEXT)
        .selected(chosen)
}
