//! Selection opens the existing story player at its authored resolution.
//! Its viewport is a separate, bounded region below the card's heading.

use super::{Inputs, Message, PREVIEW, State};
use crate::screens::tools::{Tool, caption, empty, entry, note};
use kit_base::tokens::{color, shadow, size, space};
use kit_frame::frame::Role;
use kit_ui::element::{Action, Element, TextAlign};
use kit_ui::widgets::amethyst::{self, Card, preferences::rule};
use vellum_messages::Msg;

pub(super) fn view(state: &State, mut input: Inputs, tool: Tool) -> Element {
    let words = &input.words;
    let card = Card::fit(input.window, input.compact);
    if tool == Tool::Preview {
        let mut body = card.body().gap(space::M);
        if let Some(name) = &state.selected {
            body = body
                .child(
                    note(name)
                        .color(color::AMETHYST_HEADING)
                        .text_align(TextAlign::Center)
                        .fit(true),
                )
                .child(
                    Element::new(Role::Region)
                        .name(PREVIEW)
                        .min_width(0.0)
                        .min_height(size::AMETHYST_TARGET)
                        .grow(1.0)
                        .basis(0.0)
                        .background(color::AMETHYST_SOCKET)
                        .radius(size::AMETHYST_FIELD_RADIUS)
                        .border((color::AMETHYST_RIM, size::AMETHYST_HAIRLINE))
                        .box_shadow(shadow::AMETHYST_INSET.to_vec()),
                )
                .children(
                    state
                        .details
                        .as_deref()
                        .map(|details| note(details).text_align(TextAlign::Center).fit(true)),
                );
        } else {
            body = body.child(empty(&words.format(&Msg::screen_no_stories())));
        }
        let footer = state.timed.then(|| {
            card.footer([card
                .action(&words.format(&Msg::screen_replay()))
                .on_press(Message::Restart)])
        });
        return tool.show(card, words, body, footer);
    }

    input.search.placeholder = words.format(&Msg::table_viewer_search());
    let query = words.lower(&state.filter);
    let mut rows = Vec::new();
    let mut group = None;
    for story in &*state.stories {
        if !words.lower(&story.name).contains(&query) {
            continue;
        }
        let path = story.name.strip_prefix("story/").unwrap_or(&story.name);
        let (package, label) = path.split_once('/').unwrap_or(("", path));
        let category = (package, story.feature.as_deref());
        if group == Some(category) {
            rows.push(rule());
        } else {
            group = Some(category);
            let heading = story.feature.as_ref().map_or_else(
                || package.to_owned(),
                |feature| format!("{package} / {feature}"),
            );
            rows.push(caption(&heading));
        }
        rows.push(
            entry(
                label,
                state.selected.as_ref() == Some(&story.name),
                Action::new(Message::Preview(story.name.clone())),
            )
            .name(&story.name),
        );
    }
    if rows.is_empty() {
        let message = if state.stories.is_empty() {
            Msg::screen_no_stories()
        } else {
            Msg::hud_remaining_no_matching_names()
        };
        rows.push(empty(&words.format(&message)));
    }
    let body = card
        .body()
        .gap(0.0)
        .children((!state.stories.is_empty()).then(|| {
            amethyst::text_field(super::SEARCH, &input.search).margin([0.0, 0.0, space::M, 0.0])
        }))
        .children(rows);
    tool.show(card, words, body, None)
}
