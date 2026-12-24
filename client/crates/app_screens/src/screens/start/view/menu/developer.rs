//! Developer Settings: what a tester changes and watches while testing multiplayer.

use super::Inputs;
use crate::links::PeerLink;
use crate::screens::settings::Message as SettingsMessage;
use crate::screens::start::State;
use crate::screens::tools::note;
use crate::settings::Setting;
use kit_base::tokens::{color, space, type_style};
use kit_ui::element::{Action, Align, Element, Justify, column, row, text};
use kit_ui::widgets::amethyst::{Card, preferences::heading};
use kit_ui::widgets::icons;
use vellum_messages::Msg;

pub(super) fn view(card: Card, state: &State, input: &Inputs) -> Element {
    let words = input.words;
    let relay = column()
        .shrink(0.0)
        .child(card.preference_toggle(
            &words.format(&Msg::screen_always_relay()),
            input.always_relay,
            None,
            Action::new(SettingsMessage::Change(Setting::AlwaysRelay(
                !input.always_relay,
            ))),
        ))
        .child(note(&words.format(&Msg::screen_after_restart())).color(color::TEXT_DIM));
    let links = &state.multiplayer.links;
    let rows: Vec<Element> = if links.is_empty() {
        vec![line(&words.format(&Msg::screen_no_connections()), None)]
    } else {
        links
            .iter()
            .map(|link| line(&link.player, Some(&words.format(&route(link)))))
            .collect()
    };
    card.body().gap(space::L).child(relay).child(heading(
        icons::LINK,
        &words.format(&Msg::screen_connections()),
        rows,
    ))
}

/// How the packets of `link` travel, with the round trip once one is measured.
fn route(link: &PeerLink) -> Msg {
    match (link.relayed, link.round_trip_ms) {
        (true, Some(ms)) => Msg::screen_link_relayed_ms(ms.to_string()),
        (true, None) => Msg::screen_link_relayed(),
        (false, Some(ms)) => Msg::screen_link_direct_ms(ms.to_string()),
        (false, None) => Msg::screen_link_direct(),
    }
}

fn line(name: &str, value: Option<&str>) -> Element {
    row()
        .shrink(0.0)
        .gap(space::M)
        .margin([space::M, 0.0, space::M, 0.0])
        .align_items(Align::Center)
        .justify_content(Justify::SpaceBetween)
        .child(
            text(name)
                .style(type_style::CAPTION)
                .color(color::TEXT)
                .min_width(0.0),
        )
        .children(value.map(|value| {
            text(value)
                .style(type_style::CAPTION)
                .color(color::HEADING)
                .shrink(0.0)
        }))
}
