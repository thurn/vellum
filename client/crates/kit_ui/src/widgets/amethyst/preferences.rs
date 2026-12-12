//! Settings keeps control hit regions independent from the visible marks.
//! Row labels, headings and the space between them share one glass surface.

use super::controls::{chevron, label, setting};
use super::{Card, divider};
use crate::element::{
    Action, Align, Element, Justify, Position, Shown, TextAlign, column, row, text,
};
use crate::widgets::{IconId, icons};
use kit_base::paint::MenuSurface;
use kit_base::tokens::{color, gradient, ratio, shadow, size, space, type_style};
use kit_frame::frame::Role;

/// The label and the info target share a column. The target follows the
/// last line after shaping. Its full rectangle is reserved before wrapping.
pub struct Help {
    pub action: Action,
    pub explanation: Option<String>,
}

fn annotation(name: &str, help: &Help) -> Element {
    let mut info = Element::new(Role::Button)
        .surface(MenuSurface::Button)
        .radius(size::AMETHYST_TARGET / 2.0)
        .name(&format!("{name} info"))
        .width(size::AMETHYST_TARGET)
        .height(size::AMETHYST_TARGET)
        .shrink(0.0)
        .background([0; 4])
        .border(([0; 4], 0.0))
        .color(if help.explanation.is_some() {
            color::AMETHYST_TEXT
        } else {
            color::AMETHYST_SILVER
        })
        .selected(help.explanation.is_some())
        .position(Position::Absolute);
    info.shows = Some(Shown::Icon(icons::INFO, icons::BUTTON_SIDE));
    info.press = Some(help.action.clone());
    info
}

fn caption(name: &str) -> Element {
    text(name)
        .style(type_style::AMETHYST_CAPTION)
        .color(color::AMETHYST_TEXT)
        .min_width(0.0)
}

fn explain(line: Element, help: Option<Help>) -> Element {
    setting()
        .child(line)
        .children(help.and_then(|h| h.explanation).map(|words| {
            text(&words)
                .style(type_style::AMETHYST_HELP)
                .color(color::AMETHYST_HEADING)
                .margin([0.0, 0.0, space::M, 0.0])
        }))
}

pub(super) fn caret(open: bool) -> Element {
    let mut arrow = chevron(open);
    let mut strokes = [gradient::AMETHYST_DOWN, gradient::AMETHYST_UP];
    if open {
        strokes.reverse();
    }
    for (side, ink) in arrow.children.iter_mut().zip(strokes) {
        side.style.background_image = vec![ink];
    }
    arrow
}

fn tick() -> Element {
    super::controls::mark().scale(ratio::AMETHYST_TICK_SCALE)
}

fn square(checked: bool) -> Element {
    let (fill, edge, shade) = if checked {
        (
            gradient::AMETHYST_CHECKED,
            color::AMETHYST_HEADING,
            shadow::AMETHYST_LIT.to_vec(),
        )
    } else {
        (
            gradient::AMETHYST_EMPTY,
            color::AMETHYST_RIM,
            shadow::AMETHYST_INSET.to_vec(),
        )
    };
    row()
        .width(size::AMETHYST_CHECK)
        .height(size::AMETHYST_CHECK)
        .shrink(0.0)
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .radius(space::S)
        .border((edge, size::AMETHYST_HAIRLINE))
        .background_image(vec![fill])
        .box_shadow(shade)
        .parent_highlight_shadow(&shadow::AMETHYST_POINTED)
        .passes(true)
        .children(checked.then(tick))
}

pub fn heading(icon: IconId, title: &str, rows: impl IntoIterator<Item = Element>) -> Element {
    let mut group = super::section(icon, title).gap(0.0);
    let heading = &mut group.children[0];
    heading.style.gap = space::M;
    heading.children[1].style.text = type_style::AMETHYST_SETTINGS_SECTION;
    for (i, child) in rows.into_iter().enumerate() {
        if i > 0 {
            group.children.push(rule());
        }
        group.children.push(child);
    }
    group
}

pub fn rule() -> Element {
    row()
        .height(size::AMETHYST_HAIRLINE)
        .shrink(0.0)
        .background(color::AMETHYST_RULE)
        .passes(true)
}

fn transparent(button: Element) -> Element {
    button
        .background([0; 4])
        .border(([0; 4], 0.0))
        .min_height(size::AMETHYST_TARGET)
        .align_items(Align::Center)
}

pub fn group(title: &str, open: bool) -> Element {
    transparent(Element::new(Role::Button).name(title))
        .surface(MenuSurface::Button)
        .radius(space::S)
        .selected(open)
        .min_height(size::AMETHYST_ROW)
        .child(
            label(title)
                .color(color::AMETHYST_HEADING)
                .grow(1.0)
                .min_width(0.0),
        )
        .child(caret(open).margin([0.0, space::M, 0.0, space::M]))
}

impl Card {
    pub fn volume(self, name: &str, level: u8, readout: &str, action: Action) -> Element {
        // At phone portrait widths a short caption and the level still fit
        // side by side. Keep the longer control on its own line in landscape.
        let width = self.content_width();
        let field = if self.compact && width >= 2.0 * size::SLIDER_WIDTH - space::L {
            width - size::SLIDER_WIDTH + size::AMETHYST_TARGET
        } else {
            self.field_width()
        };
        self.preference_line(
            name,
            self.level(name, level, readout, action, Some(field)),
            None,
            field,
            size::AMETHYST_ROW,
        )
    }

    pub(super) fn content_width(self) -> f32 {
        self.width - 2.0 * (self.inset() + size::AMETHYST_HAIRLINE)
    }

    pub fn preference_toggle(
        self,
        name: &str,
        checked: bool,
        help: Option<Help>,
        action: Action,
    ) -> Element {
        let width = self.content_width();
        let target = size::AMETHYST_TARGET;
        let right = width - target;
        let room = if self.stacked_fields() {
            right
        } else {
            width / 2.0 + space::S
        };
        let available = room - if help.is_some() { target } else { 0.0 };
        let mut toggle = Element::new(Role::Toggle)
            .name(name)
            .selected(checked)
            .min_height(size::AMETHYST_ROW - size::AMETHYST_HAIRLINE)
            .align_items(Align::Center)
            .justify_content(Justify::SpaceBetween)
            .child(caption(name).width(available).margin([
                space::L - space::S,
                0.0,
                space::L - space::S,
                0.0,
            ]))
            .child(square(checked).margin([0.0, space::S, 0.0, 0.0]))
            .children(help.as_ref().map(|h| annotation(name, h)));
        toggle.press = Some(action);
        explain(toggle, help)
    }

    /// Preserve the selected value at the requested text scale. Stack the
    /// field under the label when the value and its caret need both columns.
    pub(super) fn preference_width(self, font_scale: f32) -> f32 {
        let width = self.content_width();
        let minimum = (size::SLIDER_WIDTH - space::S) * font_scale;
        if self.compact && width >= 2.0 * minimum {
            width / 2.0
        } else if self.field_width() < minimum {
            width
        } else {
            self.field_width()
        }
    }

    pub(super) fn preference_line(
        self,
        name: &str,
        control: Element,
        help: Option<Help>,
        field: f32,
        height: f32,
    ) -> Element {
        let reserve = if help.is_some() {
            size::AMETHYST_TARGET
        } else {
            0.0
        };
        let width = self.content_width();
        let stacked = field >= width;
        let available = if stacked {
            width
        } else {
            width - field - space::M
        };
        let title = caption(name).width(available - reserve).min_height(reserve);
        let row = if stacked {
            column()
                .gap(if help.is_some() { space::M } else { space::S })
                .child(title)
                .child(control.width(field))
                .margin([space::S, 0.0, space::S, 0.0])
        } else {
            row()
                .align_items(Align::Center)
                .justify_content(Justify::SpaceBetween)
                .child(title)
                .child(control.width(field))
        };
        let mut line = row
            .min_height(height - size::AMETHYST_HAIRLINE)
            .children(help.as_ref().map(|h| annotation(name, h)));
        line.role = Role::Custom("preference");
        explain(line, help)
    }

    pub fn preferences(
        self,
        title: &str,
        close_name: &str,
        close: Action,
        sections: impl IntoIterator<Item = Element>,
    ) -> Element {
        let header = self.preferences_header(title, close_name, close);
        let mut body = self.body().gap(space::L - space::S).children(sections);
        // The lower rays of the star stay entirely above the scroll clip.
        // The opening section needs less leading than a section between rows.
        body.style.padding[0] = 0.0;
        if let Some(first) = body
            .children
            .first_mut()
            .and_then(|section| section.children.first_mut())
        {
            first.style.min_height = Some(size::AMETHYST_ROW - space::L);
            first.style.margin[2] = 2.0 * space::S;
        }
        let foot = if self.compact {
            space::L
        } else {
            size::AMETHYST_ROW
        };
        let arrow = caret(false)
            .scale(ratio::AMETHYST_HINT_SCALE)
            .passes(true)
            .background_image(vec![gradient::AMETHYST_AURA]);
        let mut tail = column()
            .height(foot)
            .align_items(Align::Center)
            .justify_content(Justify::Center)
            .child(arrow);
        tail.role = Role::Custom("scroll hint");
        let mut root = self.assemble(header, body, Some(tail)).name("settings");
        let panel = &mut root.children[0];
        let sheet = &mut panel.children[1];
        sheet.style.scroll_fade = Some(space::L);
        if let Some(bar) = sheet
            .children
            .last_mut()
            .filter(|e| e.role == Role::Custom("scrollbar"))
        {
            bar.children.clear();
            "settings scroll".clone_into(&mut bar.name);
            bar.style.background_image = vec![gradient::AMETHYST_SCROLL];
            bar.style.box_shadow = shadow::AMETHYST_LIT.to_vec();
            let rail = row()
                .position(Position::Absolute)
                .width(size::AMETHYST_RULE)
                .radius(size::AMETHYST_RULE / 2.0)
                .background(color::AMETHYST_SOCKET)
                .passes(true);
            sheet.children.insert(sheet.children.len() - 1, rail);
        }
        self.reflect(panel);
        root
    }

    fn preferences_header(self, title: &str, close_name: &str, close: Action) -> Element {
        let mut button = transparent(Element::new(Role::Button).name(close_name))
            .width(size::ICON_BUTTON)
            .height(size::ICON_BUTTON)
            .justify_content(Justify::Center)
            .shrink(0.0);
        let side = size::ICON_BUTTON - space::M;
        let mut x = row()
            .width(side)
            .height(side)
            .radius(side / 2.0)
            .border((color::AMETHYST_SILVER, size::AMETHYST_HAIRLINE))
            .background(color::AMETHYST_PANEL)
            .color(color::AMETHYST_TEXT)
            .box_shadow(shadow::AMETHYST_INSET.to_vec())
            .parent_highlight_shadow(&shadow::AMETHYST_POINTED)
            .passes(true);
        x.shows = Some(Shown::Icon(icons::CLOSE, icons::BUTTON_SIDE));
        button = button.child(x);
        button.press = Some(close);
        button.dismisses = true;
        let style = self.display_type(
            type_style::AMETHYST_SETTINGS_TITLE,
            type_style::AMETHYST_SECTION.size,
        );
        let mut light = divider(self.inset() / 2.0, 0.0);
        light.children[0].style.scale = if self.compact {
            1.0
        } else {
            ratio::AMETHYST_STAR_SCALE
        };
        row()
            .align_items(Align::Center)
            .min_height(size::AMETHYST_HEADER * self.scale)
            .padding(if self.compact {
                space::S
            } else {
                space::L + space::S
            })
            .children(
                (self.width >= size::AMETHYST_TITLE_ROOM)
                    .then(|| row().width(size::ICON_BUTTON).shrink(0.0)),
            )
            .child(
                text(title)
                    .style(style)
                    .margin([space::S, 0.0, 0.0, 0.0])
                    .drop_shadow(shadow::OPENING_TITLE.to_vec())
                    .text_align(TextAlign::Center)
                    .color(color::AMETHYST_TEXT)
                    .fit(true)
                    .min_width(0.0)
                    .basis(0.0)
                    .grow(1.0),
            )
            .child(button)
            .child(light)
            .margin([0.0, 0.0, space::L, 0.0])
    }

    fn reflect(self, panel: &mut Element) {
        let inset = size::AMETHYST_GLASS_INSET;
        let pane = row()
            .position(Position::Absolute)
            .inset([Some(inset); 4])
            .radius(size::AMETHYST_RADIUS)
            .passes(true)
            .background(color::AMETHYST_GLASS_TINT);
        let mut pane = pane;
        for (upper, gradient) in [
            (true, gradient::AMETHYST_STREAK),
            (false, gradient::AMETHYST_BOUNCE),
        ] {
            let edge = upper.then_some(0.0);
            let far = (!upper).then_some(0.0);
            pane = pane.child(
                row()
                    .position(Position::Absolute)
                    .width(self.width * ratio::AMETHYST_STREAK_WIDTH)
                    .height(self.height * ratio::AMETHYST_STREAK_HEIGHT)
                    .inset([edge, far, far, edge])
                    .background_image(vec![gradient]),
            );
            let y = self.height * ratio::AMETHYST_CATCH_RADIUS;
            let x = self.width * ratio::AMETHYST_CATCH_OFFSET;
            let near = upper.then_some(-y);
            let far = (!upper).then_some(-y);
            pane = pane.child(
                row()
                    .position(Position::Absolute)
                    .width(self.width * ratio::AMETHYST_CATCH_WIDTH)
                    .height(y * 2.0)
                    .inset([near, (!upper).then_some(x), far, upper.then_some(x)])
                    .background_image(vec![gradient::AMETHYST_CATCH]),
            );
        }
        panel.children.insert(0, pane);
    }
}
