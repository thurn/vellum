//! The Amethyst design system gallery: a scrollable overview of Vellum's menu and in-game
//! design system linked from the About page's header, with dedicated detail pages for each topic.

mod controls;
mod icons;
mod in_game;
mod motion;
mod palette;
mod typography;

use crate::screens::start::{
    Inputs, Message as StartMessage,
    menu::{MenuAction, Page},
};
use kit_base::paint::MenuSurface;
use kit_base::tokens::{color, gradient, shadow, size, space, type_style};
use kit_frame::frame::Role;
use kit_ui::element::{Action, Align, Element, Justify, Shown, TextAlign, column, row, text};
use kit_ui::input::PadButton;
use kit_ui::widgets::amethyst::{Card, preferences};
use kit_ui::widgets::{IconId, button, icon_button, icons as ui_icons, pass_on, primary};
use vellum_messages::Msg;

/// The name of the interactive text field inside the Menu Controls detail page.
pub const SAMPLE_FIELD: &str = "amethyst sample";

/// The six reference topics linked from the top-level Amethyst gallery page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Topic {
    Palette,
    Typography,
    Controls,
    InGame,
    Icons,
    Motion,
}

impl Topic {
    /// Every topic in the order the overview page presents it.
    pub const ALL: [Self; 6] = [
        Self::Palette,
        Self::Typography,
        Self::Controls,
        Self::InGame,
        Self::Icons,
        Self::Motion,
    ];

    /// The route slug used for library-swap handoff.
    #[must_use]
    pub const fn route(self) -> &'static str {
        match self {
            Self::Palette => "amethyst-palette",
            Self::Typography => "amethyst-typography",
            Self::Controls => "amethyst-controls",
            Self::InGame => "amethyst-in-game",
            Self::Icons => "amethyst-icons",
            Self::Motion => "amethyst-motion",
        }
    }

    /// What both the overview link button and the detail page header call this topic.
    #[must_use]
    pub fn title(self) -> Msg {
        match self {
            Self::Palette => Msg::screen_amethyst_palette(),
            Self::Typography => Msg::screen_amethyst_typography(),
            Self::Controls => Msg::screen_amethyst_controls(),
            Self::InGame => Msg::screen_amethyst_in_game(),
            Self::Icons => Msg::screen_amethyst_icons(),
            Self::Motion => Msg::screen_amethyst_motion(),
        }
    }
}

/// Interactive controls inside the Amethyst gallery. All state is ephemeral and never modifies
/// real player settings or saved games.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Message {
    Press,
    TogglePrimary,
    ToggleSecondary,
    ToggleInfo,
    ToggleDropdown,
    ChooseOption(usize),
    Level(u8),
    Segment(u8),
    ToggleDisclosure,
    ToggleBinding,
    ToggleFullControl,
    FocusOption(u8),
    SampleText(String),
}

/// Ephemeral demo state shared while browsing the Amethyst gallery.
#[derive(Debug)]
#[allow(clippy::struct_excessive_bools)] // Each flag represents one independent interactive sample control.
pub struct Demo {
    pub presses: u32,
    pub toggle_primary: bool,
    pub toggle_secondary: bool,
    pub info_open: bool,
    pub dropdown_open: bool,
    pub dropdown_choice: usize,
    pub slider_level: u8,
    pub segment: u8,
    pub disclosure_open: bool,
    pub binding_active: bool,
    pub full_control: bool,
    pub focus_saved: u8,
    pub sample_text: String,
}

impl Default for Demo {
    fn default() -> Self {
        Self {
            presses: 0,
            toggle_primary: true,
            toggle_secondary: false,
            info_open: false,
            dropdown_open: false,
            dropdown_choice: 0,
            slider_level: 70,
            segment: 2,
            disclosure_open: true,
            binding_active: false,
            full_control: false,
            focus_saved: 0,
            sample_text: String::new(),
        }
    }
}

impl Demo {
    /// Applies an interactive demo message and returns whether the view changed.
    pub fn update(&mut self, message: &Message) -> bool {
        match message {
            Message::Press => self.presses = self.presses.saturating_add(1),
            Message::TogglePrimary => self.toggle_primary = !self.toggle_primary,
            Message::ToggleSecondary => self.toggle_secondary = !self.toggle_secondary,
            Message::ToggleInfo => {
                self.dropdown_open = false;
                self.info_open = !self.info_open;
            }
            Message::ToggleDropdown => {
                self.info_open = false;
                self.dropdown_open = !self.dropdown_open;
            }
            Message::ChooseOption(index) => {
                self.dropdown_choice = *index;
                self.dropdown_open = false;
            }
            Message::Level(level) => self.slider_level = (*level).min(100),
            Message::Segment(value) => self.segment = *value,
            Message::ToggleDisclosure => self.disclosure_open = !self.disclosure_open,
            Message::ToggleBinding => self.binding_active = !self.binding_active,
            Message::ToggleFullControl => self.full_control = !self.full_control,
            Message::FocusOption(value) => self.focus_saved = *value,
            Message::SampleText(text) => self.sample_text.clone_from(text),
        }
        true
    }

    /// Closes any open dropdown or info popup inside the gallery.
    pub fn close_popups(&mut self) -> bool {
        let was_open = self.dropdown_open || self.info_open;
        self.dropdown_open = false;
        self.info_open = false;
        was_open
    }

    /// Whether a dropdown or info popup is open in the gallery.
    #[must_use]
    pub fn popup_open(&self) -> bool {
        self.dropdown_open || self.info_open
    }
}

/// The current level of the Amethyst gallery sample slider, if `action` belongs to it.
#[must_use]
pub fn slider_level(action: &Action) -> Option<u8> {
    match action.downcast_ref::<StartMessage>() {
        Some(StartMessage::Amethyst(Message::Level(level))) => Some(*level),
        _ => None,
    }
}

/// The press action that moves the Amethyst gallery sample slider to `level`.
#[must_use]
pub fn slider_to(action: &Action, level: u8) -> Option<Action> {
    slider_level(action).map(|_| Action::new(StartMessage::Amethyst(Message::Level(level))))
}

/// Whether `action` toggles the Amethyst gallery's sample info popup, so Left/Right navigation
/// moves between the checkbox row and its info button just as in Settings.
#[must_use]
pub fn is_info(action: &Action) -> bool {
    matches!(
        action.downcast_ref::<StartMessage>(),
        Some(StartMessage::Amethyst(Message::ToggleInfo))
    )
}

pub(super) fn action(message: Message) -> Action {
    Action::new(StartMessage::Amethyst(message))
}

pub(super) fn msg(message: Message) -> StartMessage {
    StartMessage::Amethyst(message)
}

/// Renders the scrollable top-level overview of the Amethyst design system, previewing each
/// topic and linking to its dedicated detail page.
#[must_use]
pub fn overview(card: Card, demo: &Demo, input: &Inputs) -> Element {
    let words = input.words;
    let section = |icon: IconId, topic: Topic, summary: Msg, preview: Element| {
        let link = card
            .button(&words.format(&topic.title()))
            .on_press(StartMessage::Menu(MenuAction::Visit(Page::AmethystTopic(
                topic,
            ))))
            .align_self(Align::Start);
        preferences::heading(
            icon,
            &words.format(&topic.title()),
            [column()
                .gap(space::M)
                .margin([space::M, 0.0, space::M, 0.0])
                .shrink(0.0)
                .child(help_note(&words.format(&summary)))
                .child(preview)
                .child(link)],
        )
    };

    card.body()
        .gap(space::L)
        .child(
            help_note(&words.format(&Msg::screen_amethyst_intro()))
                .color(color::AMETHYST_HEADING)
                .text_align(TextAlign::Center),
        )
        .child(section(
            ui_icons::AMETHYST,
            Topic::Palette,
            Msg::screen_amethyst_palette_summary(),
            overview_swatches(),
        ))
        .child(section(
            ui_icons::BOOK,
            Topic::Typography,
            Msg::screen_amethyst_typography_summary(),
            overview_typography(input),
        ))
        .child(section(
            ui_icons::CARDS,
            Topic::Controls,
            Msg::screen_amethyst_controls_summary(),
            card.preference_toggle(
                &words.format(&Msg::screen_amethyst_toggle_on()),
                demo.toggle_primary,
                None,
                action(Message::TogglePrimary),
            ),
        ))
        .child(section(
            ui_icons::MONITOR,
            Topic::InGame,
            Msg::screen_amethyst_in_game_summary(),
            overview_in_game(input),
        ))
        .child(section(
            ui_icons::GLOBE,
            Topic::Icons,
            Msg::screen_amethyst_icons_summary(),
            overview_icons(),
        ))
        .child(section(
            ui_icons::ACCESSIBILITY,
            Topic::Motion,
            Msg::screen_amethyst_motion_summary(),
            row().wrap(true).gap(space::S).shrink(0.0).children(
                ["5:7 card", "40 pt target", "72 ms press", "144 ms settle"].map(pill_tag),
            ),
        ))
}

fn overview_swatches() -> Element {
    row()
        .wrap(true)
        .gap(space::S)
        .shrink(0.0)
        .children(palette::CORE_SWATCHES.iter().map(|swatch| {
            row()
                .width(size::AMETHYST_TARGET)
                .height(size::AMETHYST_CHECK)
                .shrink(0.0)
                .radius(space::S)
                .background(swatch.rgba)
                .border((color::AMETHYST_SILVER, size::AMETHYST_HAIRLINE))
        }))
}

fn overview_typography(input: &Inputs) -> Element {
    let words = input.words;
    column()
        .gap(space::S)
        .shrink(0.0)
        .child(
            text(&words.format(&Msg::screen_amethyst_type_display()))
                .style(type_style::AMETHYST_SECTION)
                .color(color::AMETHYST_TEXT)
                .fit(true)
                .min_width(0.0),
        )
        .child(
            text(&words.format(&Msg::screen_amethyst_type_controls()))
                .style(type_style::AMETHYST_CAPTION)
                .color(color::AMETHYST_TEXT)
                .min_width(0.0),
        )
        .child(
            text(&words.format(&Msg::screen_amethyst_type_body()))
                .style(type_style::AMETHYST_HELP)
                .color(color::AMETHYST_HEADING)
                .min_width(0.0),
        )
}

fn overview_in_game(input: &Inputs) -> Element {
    let words = input.words;
    row()
        .wrap(true)
        .gap(space::M)
        .align_items(Align::Center)
        .shrink(0.0)
        .child(
            primary(&words.format(&Msg::screen_amethyst_submit()))
                .surface(MenuSurface::Button)
                .min_width(size::AMETHYST_BUTTON_MIN_WIDTH)
                .on_press(msg(Message::Press)),
        )
        .child(
            button(&words.format(&Msg::screen_amethyst_cancel()))
                .surface(MenuSurface::Button)
                .min_width(size::AMETHYST_BUTTON_MIN_WIDTH)
                .on_press(msg(Message::Press)),
        )
        .child(
            pass_on(
                &words.format(&Msg::screen_amethyst_pass_on()),
                size::BUTTON_HEIGHT,
            )
            .surface(MenuSurface::Button)
            .on_press(msg(Message::Press)),
        )
}

fn overview_icons() -> Element {
    row()
        .wrap(true)
        .gap(space::M)
        .align_items(Align::Center)
        .shrink(0.0)
        .children(
            [
                ui_icons::AMETHYST,
                ui_icons::WRENCH,
                ui_icons::GEAR,
                ui_icons::CARDS,
                ui_icons::LOCK,
                ui_icons::SHIELD,
                ui_icons::PHASES[2],
                ui_icons::pad_icon(PadButton::South),
            ]
            .into_iter()
            .map(|id| icon_glyph(id, color::AMETHYST_HEADING)),
        )
}

/// Renders one topic detail page inside the Amethyst menu card.
#[must_use]
pub fn detail(card: Card, topic: Topic, demo: &Demo, input: &Inputs) -> Element {
    match topic {
        Topic::Palette => palette::view(card, input),
        Topic::Typography => typography::view(card, input),
        Topic::Controls => controls::view(card, demo, input),
        Topic::InGame => in_game::view(card, demo, input),
        Topic::Icons => icons::view(card, input),
        Topic::Motion => motion::view(card, demo, input),
    }
}

pub(super) fn help_note(label: &str) -> Element {
    text(label)
        .style(type_style::AMETHYST_HELP)
        .color(color::AMETHYST_TEXT)
        .min_width(0.0)
        .shrink(0.0)
}

pub(super) fn spec_row(name: &str, value: &str) -> Element {
    row()
        .gap(space::M)
        .align_items(Align::Center)
        .justify_content(Justify::SpaceBetween)
        .shrink(0.0)
        .margin([space::S, 0.0, space::S, 0.0])
        .child(
            text(name)
                .style(type_style::AMETHYST_VALUE)
                .color(color::AMETHYST_TEXT)
                .grow(1.0)
                .basis(0.0)
                .min_width(0.0),
        )
        .child(
            text(value)
                .style(type_style::AMETHYST_BINDING)
                .color(color::AMETHYST_HEADING)
                .shrink(0.0)
                .fit(true),
        )
}

pub(super) fn pad_xy(mut element: Element, y: f32, x: f32) -> Element {
    element.style.padding = [y, x, y, x];
    element
}

pub(super) fn pill_tag(label: &str) -> Element {
    pad_xy(
        row()
            .radius(size::AMETHYST_FIELD_RADIUS)
            .background(color::AMETHYST_FIELD)
            .border((color::AMETHYST_RIM, size::AMETHYST_HAIRLINE))
            .shrink(0.0)
            .child(
                text(label)
                    .style(type_style::AMETHYST_BINDING)
                    .color(color::AMETHYST_TEXT)
                    .fit(true),
            ),
        space::S,
        space::M,
    )
}

pub(super) fn icon_glyph(id: IconId, tint: [u8; 4]) -> Element {
    let side = f32::from(ui_icons::atlas_size(id));
    let mut glyph = Element::new(Role::Icon)
        .width(side)
        .height(side)
        .shrink(0.0)
        .color(tint);
    glyph.shows = Some(Shown::Icon(id, ui_icons::atlas_size(id)));
    glyph
}

pub(super) fn table_icon_specimen(id: IconId, label: &str, press: StartMessage) -> Element {
    icon_button(id, label)
        .surface(MenuSurface::Button)
        .on_press(press)
}

pub(super) fn specimen_card(children: impl IntoIterator<Item = Element>) -> Element {
    column()
        .gap(space::S)
        .padding(space::M)
        .shrink(0.0)
        .radius(size::AMETHYST_FIELD_RADIUS)
        .background(color::AMETHYST_PANEL)
        .background_image(vec![gradient::AMETHYST_PANEL])
        .border((color::AMETHYST_SILVER, size::AMETHYST_HAIRLINE))
        .box_shadow(shadow::AMETHYST_INSET.to_vec())
        .children(children)
}
