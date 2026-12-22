//! Action buttons: a rounded rectangle under a hairline rim (or transparent at rest for a ghost
//! button). The secondary button is a near-black gradient under a blue-grey rim; the primary one
//! is a violet gradient under a lavender rim, the action a prompt expects. Neither has a flat
//! background color under its gradient. A disabled button is flat slate with dim type, and one
//! under the pointer is brighter (the flat layer's `write` draws those states).
//!
//! Rectangular buttons share one corner radius (`FIELD_RADIUS`, 7 pt) and vary along
//! three explicit axes: [`ButtonTone`], [`ButtonSize`], and [`ButtonWidth`]. By default a button
//! is a table surface (`Element::table_surface`) for in-game HUD bars; menu cards call
//! `.surface(MenuSurface::Button)` to place it on a lit card surface instead.

use super::icons;
use crate::element::{Align, Border, Element, Filter, Justify, Shown, TextAlign};
use kit_base::paint::MenuSurface;
use kit_base::tokens::{color, gradient, ratio, shadow, size, space, type_style};
use kit_frame::frame::Role;

/// The visual role of a rectangular button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonTone {
    /// The expected prompt action: violet gradient under a lavender rim and glow.
    Primary,
    /// An ordinary action: dark ink-blue gradient under a silver hairline rim.
    Secondary,
    /// Transparent at rest with no border or shadow; lit on hover or keyboard focus.
    Ghost,
}

/// The height, typography, and line-wrapping policy of a rectangular button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonSize {
    /// Fixed height (`BUTTON_HEIGHT`) with single-line shrink-to-fit text for in-game bars.
    Standard,
    /// A wrapping navigation button at the reference card size. Cards scale it to fit.
    Large,
    /// A wrapping button for form controls and dialog answers.
    Compact,
}

/// How a rectangular button claims horizontal space in its parent container.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonWidth {
    /// Natural width clamped by the size's minimum width.
    Intrinsic,
    /// Stretches across its container without shrinking.
    Full,
}

/// The variant parameters of a rectangular button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ButtonStyle {
    pub tone: ButtonTone,
    pub size: ButtonSize,
    pub width: ButtonWidth,
}

impl ButtonStyle {
    /// The default in-game secondary button: standard size, intrinsic width.
    pub const SECONDARY: Self = Self {
        tone: ButtonTone::Secondary,
        size: ButtonSize::Standard,
        width: ButtonWidth::Intrinsic,
    };

    /// The default in-game primary button: standard size, intrinsic width.
    pub const PRIMARY: Self = Self {
        tone: ButtonTone::Primary,
        size: ButtonSize::Standard,
        width: ButtonWidth::Intrinsic,
    };

    /// A compact button of `tone` and `width`, for menu cards and dialogs.
    #[must_use]
    pub const fn compact(tone: ButtonTone, width: ButtonWidth) -> Self {
        Self {
            tone,
            size: ButtonSize::Compact,
            width,
        }
    }
}

/// The styled shell of a rectangular button named `name`, with no inline text set, for buttons
/// that compose their own children (such as an icon alongside a label).
#[must_use]
pub fn button_frame(name: &str, style: ButtonStyle) -> Element {
    let mut element = Element::new(Role::Button).name(name);
    element.action_button = true;
    element.style.text_align = TextAlign::Center;
    match style.size {
        ButtonSize::Standard => {
            element.style.text = type_style::BUTTON;
            element.style.height = Some(size::BUTTON_HEIGHT);
            element.style.min_width = Some(size::BUTTON_MIN_WIDTH);
            element.style.padding = [0.0, size::BUTTON_PADDING, 0.0, size::BUTTON_PADDING];
            element.style.fit = true;
        }
        ButtonSize::Large | ButtonSize::Compact => {
            if style.size == ButtonSize::Large {
                element.style.text = type_style::NAVIGATION;
                element.style.min_height = Some(size::REFERENCE * ratio::ACTION_HEIGHT);
                element.style.min_width = Some(size::BUTTON_MIN_WIDTH);
            } else {
                element.style.text = type_style::CAPTION;
                element.style.min_height = Some(size::COMPACT_HEIGHT);
                element.style.min_width = Some(size::BUTTON_COMPACT_MIN_WIDTH);
            }
            element.style.padding = [
                space::S,
                size::BUTTON_PADDING,
                space::S,
                size::BUTTON_PADDING,
            ];
            element.style.fit = false;
        }
    }
    match style.width {
        ButtonWidth::Intrinsic => {}
        ButtonWidth::Full => {
            element.style.min_width = Some(0.0);
            element.style.align_self = Some(Align::Stretch);
            element.style.shrink = 0.0;
        }
    }
    element = element
        .background([0; 4])
        .radius(size::FIELD_RADIUS)
        .table_surface(MenuSurface::Button);
    match style.tone {
        ButtonTone::Primary => {
            element.primary = true;
            element.style.box_shadow = shadow::PRIMARY.to_vec();
            element.style.background_image = vec![gradient::PRIMARY];
            element
                .border(Border::uniform(color::PRIMARY_RIM, size::HAIRLINE))
                .color(color::TEXT)
        }
        ButtonTone::Secondary => {
            element.style.box_shadow = shadow::SECONDARY.to_vec();
            element.style.background_image = vec![gradient::SECONDARY];
            element
                .border(Border::uniform(color::SILVER, size::HAIRLINE))
                .color(color::TEXT)
        }
        ButtonTone::Ghost => element
            .border(Border::uniform([0; 4], 0.0))
            .color(color::TEXT),
    }
}

/// A rectangular button showing `label` with the given [`ButtonStyle`].
#[must_use]
pub fn button_styled(label: &str, style: ButtonStyle) -> Element {
    let mut element = button_frame(label, style);
    element.text = Some(label.to_owned());
    element
}

/// A button showing `label`, named by it: as tall as every action button and at least 8 ems
/// wide, with its label centred and its corners rounded as a field's are.
#[must_use]
pub fn button(label: &str) -> Element {
    button_styled(label, ButtonStyle::SECONDARY)
}

/// The button a prompt expects to be pressed, showing `label`: violet under a lavender rim,
/// with light type.
#[must_use]
pub fn primary(label: &str) -> Element {
    button_styled(label, ButtonStyle::PRIMARY)
}

/// The round button that passes on to a later stop, named `name`: a violet face `side` across
/// under the primary button's lavender rim and glow, with the fast-forward glyph in the primary
/// button's light ink under its shadow. The face is the button itself, because the lit table
/// surface must be the element that takes the press.
#[must_use]
pub fn pass_on(name: &str, side: f32) -> Element {
    // The glyph casts the shadow, and is nudged right because its ink leans left of its box.
    // The face centres it, so a left margin of twice the nudge moves it right by the nudge.
    let glyph_size = icons::atlas_size(icons::PASS_ON);
    let mut glyph = Element::new(Role::Icon)
        .name("")
        .width(f32::from(glyph_size))
        .height(f32::from(glyph_size) * ratio::PASS_ON_GLYPH_ASPECT)
        .margin([0.0, 0.0, 0.0, 2.0 * size::PASS_ON_GLYPH_NUDGE])
        .color(color::TEXT)
        .drop_shadow(shadow::PASS_ON.to_vec())
        .passes(true);
    glyph.shows = Some(Shown::Icon(icons::PASS_ON, glyph_size));
    let mut element = Element::new(Role::Button)
        .name(name)
        .width(side)
        .height(side)
        .radius(side / 2.0)
        .background([0; 4])
        .border(Border::uniform(color::PRIMARY_RIM, size::HAIRLINE))
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .child(glyph)
        .table_surface(MenuSurface::Button);
    element.style.box_shadow = shadow::PRIMARY.to_vec();
    element.style.background_image = vec![gradient::PRIMARY];
    // The face and its glyph brighten together while the pointer is over the button.
    element.style.hover_filter = Some(Filter::Brightness(ratio::BUTTON_HOVER_BRIGHTNESS));
    element
}
