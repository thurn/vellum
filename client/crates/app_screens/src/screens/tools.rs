//! The tool pages share the menu's focus order and scrollable body. Each
//! feature owns its data and keeps its public screen name.

use super::Screen;
use super::start::{
    Message,
    menu::{MenuAction, Page},
};
use game_table::words::Words;
use kit_base::tokens::{color, gradient, size, space, type_style};
use kit_frame::frame::Role;
use kit_ui::element::{Action, Align, Element, TextAlign, column, row, text};
use kit_ui::widgets::{
    MenuRow,
    amethyst::{self, Card, preferences::rule},
    icon_button, icons,
};
use vellum_messages::Msg;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Stories,
    Preview,
    Scenarios,
    Recording,
    Playground,
    Examples,
}

impl Tool {
    #[must_use]
    pub fn opens_from(self, parent: Page) -> bool {
        matches!(
            (parent, self),
            (Page::DeveloperTools, Self::Stories | Self::Scenarios)
                | (
                    Page::Tool(Self::Scenarios),
                    Self::Recording | Self::Playground | Self::Stories
                )
                | (Page::Tool(Self::Playground), Self::Examples)
                | (Page::Tool(Self::Stories), Self::Preview)
        )
    }

    #[must_use]
    pub fn screen(self) -> Screen {
        match self {
            Self::Stories | Self::Preview => Screen::Gallery,
            _ => Screen::Testing,
        }
    }

    pub(super) fn title(self) -> Msg {
        match self {
            Self::Stories => Msg::screen_stories(),
            Self::Preview => Msg::screen_gallery(),
            Self::Scenarios => Msg::screen_scenarios(),
            Self::Recording => Msg::screen_replay(),
            Self::Playground | Self::Examples => Msg::screen_playground(),
        }
    }

    #[must_use]
    pub fn visit(self) -> MenuAction {
        MenuAction::Visit(Page::Tool(self))
    }

    pub(super) fn link(self, card: Card, words: &Words) -> Element {
        card.action(&words.format(&self.title()))
            .on_press(Message::Menu(self.visit()))
    }

    pub(super) fn show(
        self,
        card: Card,
        words: &Words,
        body: Element,
        footer: Option<Element>,
    ) -> Element {
        let back = icon_button(icons::CLOSE, &words.format(&Msg::screen_back()))
            .on_press(Message::Menu(MenuAction::Back));
        let header = card.header(&words.format(&self.title()), back);
        let route = if self.screen() == Screen::Gallery {
            "gallery"
        } else {
            "testing"
        };
        card.assemble_named(route, header, body, footer)
    }
}

pub(super) fn note(label: &str) -> Element {
    text(label)
        .style(type_style::AMETHYST_HELP)
        .color(color::AMETHYST_TEXT)
        .min_width(0.0)
        .shrink(0.0)
}

/// Recording names and story paths can be longer than the card is wide.
/// Let them wrap before the rule, preserving the case of the identifier.
pub(super) fn caption(label: &str) -> Element {
    row()
        .gap(space::M)
        .align_items(Align::Center)
        .shrink(0.0)
        .margin([space::M, 0.0, space::M, 0.0])
        .child(
            note(label)
                .style(type_style::AMETHYST_CAPTION)
                .color(color::AMETHYST_HEADING)
                .shrink(1.0),
        )
        .child(
            row()
                .grow(1.0)
                .height(size::AMETHYST_HAIRLINE)
                .background_image(vec![gradient::AMETHYST_RULE]),
        )
}

pub(super) fn empty(label: &str) -> Element {
    note(label)
        .style(type_style::AMETHYST_LABEL)
        .text_align(TextAlign::Center)
        .margin([space::L, 0.0, space::L, 0.0])
}

pub(super) fn choices(rows: impl IntoIterator<Item = Element>) -> Element {
    let mut list = column().shrink(0.0);
    for (index, row) in rows.into_iter().enumerate() {
        if index > 0 {
            list.children.push(rule());
        }
        list.children.push(row);
    }
    list
}

/// The row grows to fit its full label. A previous choice keeps its check
/// mark even while a different row has keyboard or controller focus.
pub(super) fn entry(label: &str, selected: bool, action: Action) -> Element {
    let mut item = MenuRow::new(label);
    item.checked = selected;
    item.action = Some(action);
    let mut row = amethyst::option(&item).min_height(size::AMETHYST_ROW - size::AMETHYST_HAIRLINE);
    row.role = Role::Button;
    row.focus = true;
    row
}
