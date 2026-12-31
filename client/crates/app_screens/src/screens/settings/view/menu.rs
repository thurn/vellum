//! The Settings card, shown on the main menu and over a game: all settings in one scroll. The
//! page reuses the sheet's messages so both views save the same values and host requests.

mod preferences;

use super::super::{Dropdown, Info, Inputs, Message, State};
use super::{compact, graphics, input, operating_system_decides, section};
use crate::settings::{
    FontScale, FpsLimit, Graphics, ReduceMotion, RenderScale, Setting, WindowMode,
};
use kit_base::tokens::{color, type_style};
use kit_ui::element::{Action, Element, LayerDepth, text};
use kit_ui::widgets::{
    MenuRow,
    amethyst::{Card, preferences::Help},
    icons,
};
use vellum_messages::Msg;

pub(in crate::screens::settings) fn view(state: &State, input: &Inputs) -> Element {
    let card = Card::fit(input.window, compact(input));
    let page = Page { card, input, state };
    let title = |msg| input.words.format(&msg);
    let sections = [
        section(
            icons::CARDS,
            &title(Msg::screen_tab_gameplay()),
            page.gameplay(),
        ),
        section(
            icons::MONITOR,
            &title(Msg::screen_tab_graphics()),
            page.graphics(),
        ),
        section(
            icons::ACCESSIBILITY,
            &title(Msg::screen_section_accessibility()),
            page.accessibility(),
        ),
        section(icons::VOLUME, &title(Msg::screen_tab_audio()), page.audio()),
        section(
            icons::GLOBE,
            &title(Msg::screen_section_language_privacy()),
            page.privacy(),
        ),
    ];
    let bindings = (!operating_system_decides(input)).then(|| {
        section(
            icons::KEYBOARD,
            &title(Msg::screen_tab_input()),
            input::rows(input, card),
        )
    });
    // The card takes every press meant for what is under it, the table's cards in a game, and
    // stands above raised or shown cards there, such as an open card browser.
    let mut root = card
        .preferences(
            &title(Msg::screen_settings()),
            &title(Msg::screen_close()),
            Action::new(Message::Close),
            sections.into_iter().chain(bindings).flatten(),
        )
        .modal()
        .holds_focus();
    root.layer_depth = LayerDepth::Foreground;
    root
}

struct Page<'a> {
    card: Card,
    input: &'a Inputs,
    state: &'a State,
}

impl Page<'_> {
    fn help(&self, info: Info) -> Help {
        Help {
            action: Action::new(Message::Info(info)),
            words: self.input.words.format(&info.explanation()),
            open: self.state.info == Some(info),
            more: Some((
                self.input.words.format(&Msg::screen_privacy_policy()),
                Action::new(Message::PrivacyPolicy),
            )),
        }
    }

    fn checkbox(
        &self,
        label: &Msg,
        checked: bool,
        setting: Setting,
        info: Option<Info>,
    ) -> Element {
        let label = self.input.words.format(label);
        self.card.preference_toggle(
            &label,
            checked,
            info.map(|id| self.help(id)),
            Action::new(Message::Change(setting)),
        )
    }

    fn field(
        &self,
        field: Dropdown,
        chosen: Setting,
        options: impl IntoIterator<Item = (Setting, String)>,
    ) -> Element {
        let name = match field {
            Dropdown::Language => Msg::screen_language(),
            Dropdown::Quality => Msg::screen_quality_level(),
            Dropdown::FpsLimit => Msg::screen_fps_limit(),
            Dropdown::Resolution => Msg::screen_resolution(),
            Dropdown::FontScale => Msg::screen_font_scale(),
            Dropdown::ReduceMotion => Msg::screen_reduce_motion(),
        };
        let label = self.input.words.format(&name);
        let rows: Vec<_> = options
            .into_iter()
            .map(|(setting, value)| {
                let mut row = MenuRow::new(&value);
                row.checked = setting == chosen;
                row.enabled = setting != Setting::Graphics(Graphics::Enhanced)
                    || !self.state.enhanced_unavailable;
                row.action = row.enabled.then(|| Action::new(Message::Change(setting)));
                row
            })
            .collect();
        let selected = rows
            .iter()
            .find(|row| row.checked)
            .expect("the current value is a choice");
        self.card.preference_dropdown(
            &label,
            &selected.label,
            (self.state.dropdown == Some(field)).then_some(&rows),
            Action::new(Message::Dropdown(field)),
            None,
            self.input.settings.font_scale.factor(),
        )
    }

    fn gameplay(&self) -> [Element; 4] {
        let s = self.input.settings;
        [
            self.checkbox(
                &Msg::screen_auto_tap(),
                s.auto_tap,
                Setting::AutoTap(!s.auto_tap),
                None,
            ),
            self.checkbox(
                &Msg::screen_auto_order_triggers(),
                s.auto_order,
                Setting::AutoOrder(!s.auto_order),
                None,
            ),
            self.checkbox(
                &Msg::screen_auto_choose_replacements(),
                s.auto_replacement,
                Setting::AutoReplacement(!s.auto_replacement),
                None,
            ),
            self.checkbox(
                &Msg::screen_full_control(),
                s.full_control,
                Setting::FullControl(!s.full_control),
                None,
            ),
        ]
    }

    fn graphics(&self) -> Vec<Element> {
        let s = self.input.settings;
        let words = &self.input.words;
        let mut rows = vec![self.field(
            Dropdown::Quality,
            Setting::Graphics(s.graphics),
            Graphics::ALL.iter().map(|&value| {
                (
                    Setting::Graphics(value),
                    words.format(&graphics::quality_label(value)),
                )
            }),
        )];
        if self.state.enhanced_unavailable {
            rows.push(
                text(&words.format(&Msg::screen_enhanced_unavailable()))
                    .style(type_style::HELP)
                    .color(color::HEADING),
            );
        }
        if !operating_system_decides(self.input) {
            rows.push(self.field(
                Dropdown::FpsLimit,
                Setting::FpsLimit(s.fps_limit),
                FpsLimit::ALL.iter().map(|&value| {
                    (
                        Setting::FpsLimit(value),
                        words.format(&graphics::limit_label(value)),
                    )
                }),
            ));
            let fullscreen = s.window_mode == WindowMode::Fullscreen;
            let next = if fullscreen {
                WindowMode::Windowed
            } else {
                WindowMode::Fullscreen
            };
            rows.push(self.checkbox(
                &Msg::screen_full_screen(),
                fullscreen,
                Setting::WindowMode(next),
                None,
            ));
            rows.push(if fullscreen {
                self.field(
                    Dropdown::Resolution,
                    Setting::RenderScale(s.render_scale),
                    RenderScale::ALL.iter().map(|&value| {
                        (
                            Setting::RenderScale(value),
                            words.format(&graphics::render_size_label(self.input, value)),
                        )
                    }),
                )
            } else {
                self.field(
                    Dropdown::Resolution,
                    Setting::WindowSize(s.window_size),
                    graphics::window_sizes(self.input).into_iter().map(|value| {
                        (
                            Setting::WindowSize(value),
                            words.format(&graphics::size_label(value)),
                        )
                    }),
                )
            });
        }
        rows.push(self.checkbox(
            &Msg::screen_fps_monitor(),
            s.fps_monitor,
            Setting::FpsMonitor(!s.fps_monitor),
            None,
        ));
        rows
    }

    fn accessibility(&self) -> [Element; 3] {
        let s = self.input.settings;
        let words = &self.input.words;
        [
            self.field(
                Dropdown::FontScale,
                Setting::FontScale(s.font_scale),
                FontScale::ALL.iter().map(|&value| {
                    (
                        Setting::FontScale(value),
                        graphics::percent(words, value.percent()),
                    )
                }),
            ),
            self.field(
                Dropdown::ReduceMotion,
                Setting::ReduceMotion(s.reduce_motion),
                ReduceMotion::ALL.iter().map(|&value| {
                    (
                        Setting::ReduceMotion(value),
                        words.format(&graphics::motion_label(value)),
                    )
                }),
            ),
            self.checkbox(
                &Msg::screen_colorblind_indicators(),
                s.colourblind,
                Setting::Colourblind(!s.colourblind),
                None,
            ),
        ]
    }
}
