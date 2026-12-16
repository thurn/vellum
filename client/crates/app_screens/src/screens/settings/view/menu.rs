//! The main menu shows all settings in one scroll. The page reuses the
//! sheet's messages so both views save the same values and host requests.

mod preferences;

use super::super::{Dropdown, Info, Inputs, Message, State};
use super::{compact, graphics, input};
use crate::settings::{
    FontScale, FpsLimit, Graphics, ReduceMotion, RenderScale, Setting, WindowMode,
};
use kit_base::tokens::{color, type_style};
use kit_ui::element::{Action, Element, text};
use kit_ui::widgets::{
    MenuRow,
    amethyst::{
        Card,
        preferences::{Help, heading},
    },
    icons,
};
use vellum_messages::Msg;

pub(super) fn view(state: &State, input: &Inputs) -> Element {
    let card = Card::fit(input.window, compact(input));
    let page = Page { card, input, state };
    let title = |msg| input.words.format(&msg);
    let sections = [
        heading(
            icons::CARDS,
            &title(Msg::screen_tab_gameplay()),
            page.gameplay(),
        ),
        heading(
            icons::MONITOR,
            &title(Msg::screen_tab_graphics()),
            page.graphics(),
        ),
        heading(
            icons::ACCESSIBILITY,
            &title(Msg::screen_section_accessibility()),
            page.accessibility(),
        ),
        heading(icons::VOLUME, &title(Msg::screen_tab_audio()), page.audio()),
        heading(
            icons::GLOBE,
            &title(Msg::screen_section_language_privacy()),
            page.privacy(),
        ),
        heading(
            icons::KEYBOARD,
            &title(Msg::screen_tab_input()),
            input::rows(input),
        ),
    ];
    card.preferences(
        &title(Msg::screen_settings()),
        &title(Msg::screen_close()),
        Action::new(Message::Close),
        sections,
    )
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
            explanation: (self.state.info == Some(info)).then(|| info.explanation().to_owned()),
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
        let (name, info) = match field {
            Dropdown::Language => (Msg::screen_language(), None),
            Dropdown::Quality => (Msg::screen_quality_level(), Some(Info::Quality)),
            Dropdown::FpsLimit => (Msg::screen_fps_limit(), None),
            Dropdown::Resolution => (Msg::screen_resolution(), Some(Info::Resolution)),
            Dropdown::FontScale => (Msg::screen_font_scale(), None),
            Dropdown::ReduceMotion => (Msg::screen_reduce_motion(), Some(Info::ReduceMotion)),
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
            info.map(|id| self.help(id)),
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
                Some(Info::AutoTap),
            ),
            self.checkbox(
                &Msg::screen_auto_order_triggers(),
                s.auto_order,
                Setting::AutoOrder(!s.auto_order),
                Some(Info::AutoOrder),
            ),
            self.checkbox(
                &Msg::screen_auto_choose_replacements(),
                s.auto_replacement,
                Setting::AutoReplacement(!s.auto_replacement),
                Some(Info::AutoReplacement),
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
                    .style(type_style::AMETHYST_HELP)
                    .color(color::AMETHYST_HEADING),
            );
        }
        if !compact(self.input) {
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
                Some(Info::Colourblind),
            ),
        ]
    }
}
