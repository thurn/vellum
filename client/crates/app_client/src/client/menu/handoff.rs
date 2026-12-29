//! Only stable menu destinations cross a library swap. Controls are named
//! by what they do, so changes to wording or language preserve focus. The
//! contents of editors stay out of this data.

use super::{Action, Client, ElementId, Layer, Menu, MenuAction, Page, Position, Screen};
use app_screens::screens::{
    amethyst::Topic as AmethystTopic,
    settings,
    start::{self, FormatPick, Message},
};
use serde_json::{Map, Value, json};
use vellum_protocol::MatchLength;

const PAGES: [(Page, &str); 17] = [
    (Page::Home, "home"),
    (Page::SinglePlayer, "single-player"),
    (Page::MoreSinglePlayer, "single-player/more"),
    (Page::MoreHostGame, "host-game/more"),
    (Page::Draft, "draft"),
    (Page::Multiplayer, "multiplayer"),
    (Page::HostGame, "host-game"),
    (Page::About, "about"),
    (Page::Amethyst, "amethyst"),
    (
        Page::AmethystTopic(AmethystTopic::Palette),
        AmethystTopic::Palette.route(),
    ),
    (
        Page::AmethystTopic(AmethystTopic::Typography),
        AmethystTopic::Typography.route(),
    ),
    (
        Page::AmethystTopic(AmethystTopic::Controls),
        AmethystTopic::Controls.route(),
    ),
    (
        Page::AmethystTopic(AmethystTopic::InGame),
        AmethystTopic::InGame.route(),
    ),
    (
        Page::AmethystTopic(AmethystTopic::Icons),
        AmethystTopic::Icons.route(),
    ),
    (
        Page::AmethystTopic(AmethystTopic::Motion),
        AmethystTopic::Motion.route(),
    ),
    (Page::DeveloperTools, "developer-tools"),
    (Page::DeveloperSettings, "developer-settings"),
];

fn route(page: Page) -> Option<&'static str> {
    if let Page::Format(mode) = page {
        return Some(mode.id());
    }
    PAGES
        .into_iter()
        .find(|(p, _)| *p == page)
        .map(|(_, key)| key)
}

pub(super) fn control(layer: &Layer, id: ElementId) -> Option<&'static str> {
    if layer.name_of(id) == Some(start::SEED) {
        return Some(start::SEED);
    }
    let action = layer.press_of(id)?;
    if let Some(message) = action.downcast_ref::<Message>() {
        return Some(match message {
            Message::Menu(MenuAction::Visit(page)) => return route(*page),
            Message::Menu(MenuAction::Back) => "back",
            Message::Menu(MenuAction::Quit) => "quit",
            Message::Open(Screen::Gallery) => "gallery",
            Message::Open(Screen::Testing) => "testing",
            Message::Format(mode) | Message::Host(mode, _) => mode.id(),
            Message::Opponents(1) => "one-opponent",
            Message::Opponents(2) => "two-opponents",
            Message::Opponents(3) => "three-opponents",
            Message::Opponents(4) => "four-opponents",
            Message::Opponents(5) => "five-opponents",
            Message::Dropdown(start::Side::Own) => "deck",
            Message::Dropdown(start::Side::Opponent) => "opponent-deck",
            Message::MatchLength(MatchLength::One) | Message::HostMatchLength(MatchLength::One) => {
                "best-of-one"
            }
            Message::MatchLength(MatchLength::BestOfThree)
            | Message::HostMatchLength(MatchLength::BestOfThree) => "best-of-three",
            Message::Ante | Message::HostAnte => "ante",
            Message::Effort(_) => "effort",
            Message::FairDeal => "fair",
            Message::Start(_) => "start",
            _ => return None,
        });
    }
    if matches!(
        action.downcast_ref::<settings::Message>(),
        Some(settings::Message::Open)
    ) {
        return Some("settings");
    }
    None
}

impl Menu {
    pub(in crate::client) fn can_swap(&self) -> bool {
        route(self.page).is_some() && self.press.is_none() && self.popup.is_none()
    }

    pub(super) fn path_to(&mut self, page: Page, modes: &start::ModeMenu) {
        self.parents.clear();
        if matches!(
            page,
            Page::DeveloperTools | Page::DeveloperSettings | Page::Tool(_)
        ) {
            self.parent(Page::Home, Page::About);
            self.parent(Page::About, Page::DeveloperTools);
            if page == Page::DeveloperSettings {
                self.parent(Page::DeveloperTools, page);
            } else if let Page::Tool(tool) = page {
                self.parents.push((
                    Page::DeveloperTools,
                    Position {
                        action: Some(Action::new(Message::Open(tool.screen()))),
                        ..Position::default()
                    },
                ));
            }
        } else if page == Page::Amethyst {
            self.parent(Page::Home, Page::About);
            self.parent(Page::About, Page::Amethyst);
        } else if matches!(page, Page::AmethystTopic(_)) {
            self.parent(Page::Home, Page::About);
            self.parent(Page::About, Page::Amethyst);
            self.parent(Page::Amethyst, page);
        } else if matches!(page, Page::Format(_) | Page::Draft | Page::MoreSinglePlayer) {
            self.parent(Page::Home, Page::SinglePlayer);
            if matches!(page, Page::Format(mode) if modes.more.contains(&mode)) {
                self.parent(Page::SinglePlayer, Page::MoreSinglePlayer);
                self.parent(Page::MoreSinglePlayer, page);
            } else {
                self.parent(Page::SinglePlayer, page);
            }
        } else if page == Page::MoreHostGame {
            self.parent(Page::Home, Page::Multiplayer);
            self.parent(Page::Multiplayer, Page::HostGame);
            self.parent(Page::HostGame, page);
        } else if matches!(page, Page::HostGame | Page::Room) {
            self.parent(Page::Home, Page::Multiplayer);
            self.parent(Page::Multiplayer, page);
        } else if page != Page::Home {
            self.parent(Page::Home, page);
        }
        self.page = page;
    }

    fn parent(&mut self, parent: Page, child: Page) {
        self.parents.push((
            parent,
            Position {
                action: Some(Action::new(Message::Menu(MenuAction::Visit(child)))),
                ..Position::default()
            },
        ));
    }
}

impl Client {
    pub(in crate::client) fn menu_handoff(&self) -> Option<Value> {
        let menu = self.features.menu.as_ref()?;
        let page = route(self.menu_page()?)?;
        let mut saved = json!({"route":page});
        let focus = menu.position(&self.layer);
        if let Some(key) = focus.id.and_then(|id| control(&self.layer, id)) {
            saved["control"] = json!(key);
            if let Some(top) = focus.top {
                saved["top"] = json!(top);
            }
        }
        Some(saved)
    }

    /// Rebuild the path directly. Replaying clicks could submit a form or
    /// start a session after an update changed the order of the controls.
    pub(in crate::client) fn restore_menu(
        &mut self,
        handoff: &Map<String, Value>,
        configured: bool,
    ) {
        if self.screen() != Screen::Start || self.menu_page().is_none() {
            return;
        }
        let saved = handoff.get("menu");
        let key = saved.and_then(|v| v.get("route")).and_then(Value::as_str);
        let modes = self.features.mode_menu;
        let page = PAGES
            .into_iter()
            .find(|(_, name)| Some(*name) == key)
            .filter(|(page, _)| {
                !matches!(page, Page::MoreSinglePlayer | Page::MoreHostGame)
                    || !modes.more.is_empty()
            })
            .or_else(|| {
                key.and_then(|id| modes.find(id).or_else(|| FormatPick::find(id)))
                    .map(|mode| (Page::Format(mode), mode.id()))
            })
            .map_or_else(
                || {
                    // A form the player had set up reopens on its format's deck screen.
                    if saved.is_none() && configured {
                        Page::Format(self.features.start_form().format)
                    } else {
                        Page::Home
                    }
                },
                |(p, _)| p,
            );
        let Some(menu) = self.features.menu.as_mut() else {
            return;
        };
        menu.path_to(page, modes);
        let semantic = saved
            .and_then(|v| v.get("control"))
            .and_then(Value::as_str)
            .map(str::to_owned);
        let top = saved
            .and_then(|v| v.get("top"))
            .and_then(Value::as_f64)
            .filter(|value| value.is_finite() && value.abs() <= f64::from(f32::MAX))
            .map(|value| value as f32);
        let legacy = self.features.handoff_focus.take();
        menu.arriving = Some(Position {
            name: if semantic.is_none() { legacy } else { None },
            semantic,
            top,
            ..Position::default()
        });
    }
}
